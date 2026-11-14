#!/usr/bin/env python3
"""Convert one saved monitor console log to JSON; never opens a device."""
import argparse
import json
from pathlib import Path
import re

SUMMARY = re.compile(r'c5-fd-rx: stored=(\d+) over_capacity=(\d+) read_errors=(\d+) error_callbacks=(\d+) bus_error_flags=0x([0-9a-f]+) state_transition_mask=0x([0-9a-f]+) hardware_loss=unknown$')
FRAME = re.compile(r'c5-fd-rx: rx=(\d+) node_us=(\d+) id=0x([0-9a-f]+) ide=([01]) rtr=([01]) fd=([01]) brs=([01]) esi=([01]) dlc=(\d+) length=(\d+) data=([0-9a-f]*)$')


MAX_LOG_BYTES = 1024 * 1024
FD_LENGTHS = (0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64)


def extract(text):
    if len(text.encode('utf-8')) > MAX_LOG_BYTES:
        raise ValueError('console log exceeds 1 MiB')
    lines = text.splitlines()
    summary_index = None
    summary = None
    # A truncated prefix may contain no boot marker; reject recognizable repeats.
    if sum('ESP-ROM:' in line for line in lines) > 1 or sum(line.startswith('rst:') for line in lines) > 1:
        raise ValueError('multiple boot boundaries')
    for index, line in enumerate(lines):
        candidate = SUMMARY.search(line)
        if 'c5-fd-rx: rx' in line and summary_index is None:
            raise ValueError('record precedes completed summary')
        if 'c5-fd-rx: stored' in line:
            if not candidate or summary_index is not None:
                raise ValueError('malformed or duplicate summary')
            summary_index, summary = index, candidate.groups()
    if summary is None:
        raise ValueError('expected completed capture summary')
    stored, omitted, errors, callbacks, flags, states = summary
    count = int(stored)
    if count > 16 or any(int(v) > 0xffffffff for v in (omitted, errors, callbacks)) or any(int(v, 16) > 0xffffffff for v in (flags, states)):
        raise ValueError('invalid summary values')
    following = lines[summary_index + 1:]
    if len(following) < count:
        raise ValueError('capture is incomplete')
    records = []
    for expected, line in enumerate(following[:count]):
        frame = FRAME.search(line)
        if not frame:
            raise ValueError('missing, interrupted or malformed capture record')
        index, timestamp, ident, ide, rtr, fd, brs, esi, dlc, length, data = frame.groups()
        index, timestamp, ident, ide, rtr, fd, brs, esi, dlc, length = (
            int(index), int(timestamp), int(ident, 16), int(ide), int(rtr), int(fd),
            int(brs), int(esi), int(dlc), int(length))
        if (index != expected or timestamp > 0xffffffffffffffff or
            ident > (0x1fffffff if ide else 0x7ff) or dlc > 15 or
            (fd and rtr) or (not fd and (brs or esi))):
            raise ValueError('invalid frame identity or flags')
        expected_length = 0 if rtr else (FD_LENGTHS[dlc] if fd else min(dlc, 8))
        if length != expected_length or len(data) != 2 * length:
            raise ValueError('invalid DLC or payload length')
        records.append(dict(index=index, node_us=timestamp, id=ident, ide=ide, rtr=rtr,
                            fd=fd, brs=brs, esi=esi, dlc=dlc, length=length, data=data))
    # IDF logs this after app_main returns; no later boot or capture is allowed.
    for line in following[count:]:
        if line.strip() and not re.fullmatch(r'I \(\d+\) main_task: Returned from app_main\(\)', line):
            raise ValueError('unexpected output after capture')
    return dict(stored=count, over_capacity=int(omitted), read_errors=int(errors),
                error_callbacks=int(callbacks), bus_error_flags=int(flags, 16),
                state_transition_mask=int(states, 16), hardware_loss='unknown', records=records)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('log', type=Path, help='saved console log, one capture')
    args = parser.parse_args()
    try:
        with args.log.open('rb') as stream:
            raw = stream.read(MAX_LOG_BYTES + 1)
        if len(raw) > MAX_LOG_BYTES:
            raise ValueError('console log exceeds 1 MiB')
        print(json.dumps(extract(raw.decode('utf-8')), indent=2))
    except (OSError, UnicodeError, ValueError) as exc:
        parser.exit(1, f'{exc}\n')

if __name__ == '__main__':
    main()
