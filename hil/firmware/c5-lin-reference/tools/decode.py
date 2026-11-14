#!/usr/bin/env python3
"""Inspect manually exported UART event records, without inventing wire time."""
import json
import sys


def decode(doc):
    if not isinstance(doc, dict):
        raise ValueError("capture must be an object")
    if any(type(doc.get(k)) is not int or doc[k] != 0 for k in ('dropped_events', 'discarded_bytes', 'short_reads', 'error', 'cleanup_error')) or doc.get('phase') != 4:
        raise ValueError('capture incomplete or loss reported')
    events, stored = doc.get('events'), doc.get('stored')
    if (not isinstance(events, list) or type(stored) is not int
            or not 0 <= stored <= 64 or len(events) != stored):
        raise ValueError('stored count differs from the exported monitor records')
    frames, candidate = [], None
    for event in events:
        if event['type'] == 'break':
            if candidate:
                frames.append({'raw': candidate, 'result': 'incomplete'})
            candidate = []
        elif event['type'] == 'data':
            data = event['bytes']
            if (not isinstance(data, list) or not 0 <= len(data) <= 32
                    or type(event.get('retained')) is not int or event['retained'] != len(data)
                    or type(event.get('reported')) is not int or event['reported'] != len(data)
                    or any(type(x) is not int or not 0 <= x <= 255 for x in data)):
                raise ValueError('invalid or truncated data event')
            if candidate is not None:
                candidate.extend(data)
        else:
            # Errors and unknown events prevent associating buffered data to a break.
            if candidate is not None:
                frames.append({'raw': candidate, 'result': 'interrupted'})
            candidate = None
    if candidate is not None:
        frames.append({'raw': candidate, 'result': 'incomplete'})
    for frame in frames:
        raw = frame['raw']
        if frame['result'] != 'incomplete' or len(raw) != 7 or raw[0] != 0x55:
            continue
        pid = raw[1]
        frame.update(sync=raw[0], pid=pid, data=raw[2:6], checksum=raw[6])
        ident = pid & 63
        b = lambda i: (ident >> i) & 1
        expected = ident | ((b(0)^b(1)^b(2)^b(4)) << 6) | ((1^b(1)^b(3)^b(4)^b(5)) << 7)
        if pid != expected:
            frame['result'] = 'bad_parity'
        elif pid != 0x50:
            frame['result'] = 'other_id'
        else:
            total = pid
            for byte in raw[2:6]:
                total += byte
                if total >= 256:
                    total -= 255
            frame['result'] = 'accepted_candidate' if (total ^ 255) == raw[6] else 'bad_checksum'
    return frames


if __name__ == '__main__':
    try:
        with open(sys.argv[1], encoding='utf-8') as f:
            print(json.dumps(decode(json.load(f)), indent=2))
    except (IndexError, KeyError, TypeError, ValueError, OSError) as exc:
        sys.exit(str(exc))
