#!/usr/bin/env python3
"""Decode one uniformly sampled LIN RXD CSV capture."""
import argparse
import csv
import hashlib
import io
import json
import sys

MAX_SAMPLES = 5_000_000


def analyze(levels, sample_rate, baud):
    if baud <= 0 or sample_rate <= 0 or sample_rate < 8 * baud:
        raise ValueError('sample rate must be at least 8 samples/bit')
    if len(levels) > MAX_SAMPLES or any(x not in (0, 1) for x in levels):
        raise ValueError('invalid or oversized sample stream')
    n, bit = len(levels), sample_rate // baud
    result = {'sample_rate_hz': sample_rate, 'baud': baud,
              'samples_per_bit_numerator': sample_rate, 'samples_per_bit_denominator': baud,
              'sample_count': n, 'bytes': [], 'result': 'truncated'}
    def fail(reason):
        result['result'] = reason
        return result
    # Require a visible idle before the first falling edge, never infer its beginning.
    pos = 0
    while pos < n and levels[pos] == 1:
        pos += 1
    if (pos-1)*baud < sample_rate:
        return fail('ambiguous_initial_idle')
    if pos == n:
        return fail('missing_break')
    start = pos
    while pos < n and levels[pos] == 0:
        pos += 1
    if pos == n:
        return fail('truncated')
    result['break'] = {'start_sample': start, 'end_sample_exclusive': pos, 'length_samples': pos-start}
    if (pos-start-1)*baud < 13*sample_rate:
        return fail('short_break')
    delimiter_start = pos
    while pos < n and levels[pos] == 1:
        pos += 1
    if pos == n:
        return fail('truncated')
    result['delimiter'] = {'start_sample': delimiter_start, 'end_sample_exclusive': pos,
                           'length_samples': pos-delimiter_start}
    if (pos-delimiter_start-1)*baud < sample_rate or (pos-delimiter_start+1)*baud > 4*sample_rate:
        return fail('ambiguous_delimiter')
    for index in range(7):
        if pos >= n:
            return fail('missing_response' if index >= 2 else 'truncated')
        byte_start = pos
        # For each bit, use the central quarter of its nominal interval. Each
        # byte gets a new clock origin at its observed falling start edge.
        interiors = []
        for cell in range(10):
            first = byte_start + ((8*cell+3)*sample_rate + 8*baud-1)//(8*baud)
            end = byte_start + ((8*cell+5)*sample_rate)//(8*baud) + 1
            if end > n:
                return fail('truncated')
            span = levels[first:end]
            if not span or any(v != span[0] for v in span):
                return fail('ambiguous_bit')
            interiors.append((first, end, span[0]))
        if any(level != 0 for level in levels[byte_start:interiors[0][0]+1]):
            return fail('ambiguous_bit')
        # A guard band may contain one expected transition, but never an
        # extra excursion that a centre-only sampler would otherwise hide.
        for previous, current in zip(interiors, interiors[1:]):
            segment = levels[previous[1]-1:current[0]+1]
            transitions = sum(a != b for a, b in zip(segment, segment[1:]))
            if transitions != (previous[2] != current[2]):
                return fail('ambiguous_bit')
        if interiors[0][2] != 0 or interiors[9][2] != 1:
            return fail('uart_framing_error')
        value = sum(interiors[i+1][2] << i for i in range(8))
        # The nominal boundary is an estimate: the next start edge can have
        # a different sampling phase, so search after the stop-bit interior.
        nominal_end = byte_start + (10*sample_rate + baud-1)//baud
        result['bytes'].append({'start_sample': byte_start, 'nominal_end_sample_exclusive': nominal_end,
                                'value': value})
        stop_end = interiors[9][1]
        pos = stop_end
        while pos < n and levels[pos] == 1:
            pos += 1
        if index == 6:
            if n < nominal_end + (sample_rate+baud-1)//baud + 1:
                return fail('truncated')
            if pos < n:
                return fail('ambiguous_trailing_activity')
            break
        if pos == n:
            return fail('missing_response' if index == 1 and n >= nominal_end + bit else 'truncated')
        if (pos - byte_start + 2)*baud < 10*sample_rate:
            return fail('ambiguous_interbyte_gap')
        if (pos - byte_start)*baud > 14*sample_rate:
            return fail('ambiguous_interbyte_gap')
    values = [item['value'] for item in result['bytes']]
    if values[0] != 0x55:
        return fail('bad_sync')
    pid = values[1]
    ident = pid & 63
    b = lambda i: (ident >> i) & 1
    expected = ident | ((b(0)^b(1)^b(2)^b(4)) << 6) | ((1^b(1)^b(3)^b(4)^b(5)) << 7)
    if pid != expected:
        return fail('bad_parity')
    if pid != 0x50:
        return fail('unexpected_identifier')
    total = pid
    for byte in values[2:6]:
        total += byte
        if total >= 256:
            total -= 255
    if total ^ 255 != values[6]:
        return fail('bad_checksum')
    if values[2:6] != [0x4a, 0x55, 0x93, 0xe5]:
        return fail('unexpected_data')
    return fail('accepted')


def read_csv(path, channel):
    # Parse and hash the same immutable input bytes, avoiding a receipt for a
    # different file if the source changes while the analysis is running.
    with open(path, 'rb') as f:
        raw = f.read(128_000_001)
    if len(raw) > 128_000_000:
        raise ValueError('CSV exceeds 128 MB')
    levels = []
    reader = csv.DictReader(io.StringIO(raw.decode('utf-8'), newline=''))
    if not reader.fieldnames or len(set(reader.fieldnames)) != len(reader.fieldnames) or 'sample' not in reader.fieldnames or channel not in reader.fieldnames or channel == 'sample':
        raise ValueError('CSV needs unique sample and selected channel columns')
    for row in reader:
        if len(levels) >= MAX_SAMPLES or row.get('sample') != str(len(levels)) or row.get(channel) not in ('0', '1') or None in row:
            raise ValueError('invalid, noncontiguous or oversized CSV')
        levels.append(int(row[channel]))
    return levels, hashlib.sha256(raw).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('capture')
    parser.add_argument('--channel', required=True)
    parser.add_argument('--sample-rate', required=True, type=int, help='samples per second')
    parser.add_argument('--baud', required=True, type=int, help='bits per second')
    parser.add_argument('--sample-offset', type=int, default=0, help='original capture index of CSV sample zero')
    args = parser.parse_args()
    try:
        if args.sample_offset < 0:
            raise ValueError('sample offset must be nonnegative')
        levels, digest = read_csv(args.capture, args.channel)
        report = analyze(levels, args.sample_rate, args.baud)
        report['channel'] = args.channel
        report['source_sha256'] = digest
        report['capture_sample_offset'] = args.sample_offset
        for item in [report.get('break'), report.get('delimiter'), *report['bytes']]:
            if item is not None:
                for key in ('start_sample', 'end_sample_exclusive', 'nominal_end_sample_exclusive'):
                    if key in item:
                        item['capture_' + key] = args.sample_offset + item[key]
        print(json.dumps(report, indent=2))
        return 0 if report['result'] == 'accepted' else 1
    except (ValueError, OSError, csv.Error) as exc:
        print(str(exc), file=sys.stderr)
        return 2

if __name__ == '__main__':
    sys.exit(main())
