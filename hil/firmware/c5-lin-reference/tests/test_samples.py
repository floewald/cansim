#!/usr/bin/env python3
"""Synthetic sampled evidence exercises the offline reader, never hardware."""
import importlib.util
from pathlib import Path
import csv
import json
import subprocess
import sys
import tempfile
p = Path(__file__).resolve().parents[1] / 'tools/analyze_samples.py'
spec = importlib.util.spec_from_file_location('samples', p)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
SPB = 20

def samples(pid=0x50, checksum=0x96, break_bits=14, response=True):
    out = [1] * (3 * SPB) + [0] * (break_bits * SPB) + [1] * (2 * SPB)
    data = [0x55, pid] + ([0x4a, 0x55, 0x93, 0xe5, checksum] if response else [])
    for byte in data:
        out.extend([0] * SPB)
        for bit in range(8):
            out.extend([(byte >> bit) & 1] * SPB)
        out.extend([1] * SPB)
    out.extend([1] * (2 * SPB))
    return out

valid = m.analyze(samples(), 384000, 19200)
assert valid['result'] == 'accepted'
assert valid['break']['start_sample'] == 60 and valid['break']['length_samples'] == 280
assert valid['delimiter']['length_samples'] == 40
assert [b['value'] for b in valid['bytes']] == [0x55,0x50,0x4a,0x55,0x93,0xe5,0x96]
assert valid['bytes'][0]['start_sample'] == 380
glitched = samples()
glitched[390] ^= 1
for trace, error in [(glitched, 'ambiguous_bit'),
                     (samples(checksum=0x97), 'bad_checksum'),
                     (samples(pid=0x10), 'bad_parity'),
                     (samples(break_bits=12), 'short_break'),
                     (samples(response=False), 'missing_response'),
                     (samples()[:-35], 'truncated')]:
    assert m.analyze(trace, 384000, 19200)['result'] == error

# Generate edges against an independent global integer timebase. No bit-cell
# widths or rounded edge positions are borrowed from the analyzer.
def rational_samples(pid=0x50, checksum=0x96, sync=0x55, break_bits=14):
    hz, baud = 2_000_000, 19_200
    bits = [1]*3 + [0]*break_bits + [1]*2
    for byte in [sync, pid, 0x4a, 0x55, 0x93, 0xe5, checksum]:
        bits += [0] + [(byte >> i) & 1 for i in range(8)] + [1]
    bits += [1]*3
    return [bits[(i*baud)//hz] for i in range((len(bits)*hz + baud-1)//baud)]

rational = rational_samples()
r = m.analyze(rational, 2_000_000, 19_200)
assert r['result'] == 'accepted', r
assert [b['value'] for b in r['bytes']] == [0x55,0x50,0x4a,0x55,0x93,0xe5,0x96]
assert r['break']['start_sample'] == (3*2_000_000 + 19_199)//19_200
for trace, error in [(rational_samples(break_bits=13), 'short_break'),
                     (rational_samples(sync=0x54), 'bad_sync'),
                     (rational_samples(pid=0x10), 'bad_parity'),
                     (rational_samples(checksum=0x97), 'bad_checksum')]:
    assert m.analyze(trace, 2_000_000, 19_200)['result'] == error
jitter = rational_samples()
start = r['bytes'][0]['start_sample']
jitter[start + 52] ^= 1
assert m.analyze(jitter, 2_000_000, 19_200)['result'] == 'ambiguous_bit'

try:
    m.analyze(samples(), 100000, 19200)
except ValueError:
    pass
else:
    raise AssertionError('under eight samples/bit accepted')
with tempfile.TemporaryDirectory() as tmp:
    capture = Path(tmp) / 'capture.csv'
    with capture.open('w', newline='') as f:
        writer = csv.writer(f)
        writer.writerow(['sample', 'rxd', 'unused'])
        writer.writerows((i, value, 1) for i, value in enumerate(rational))
    command = [sys.executable, str(p), str(capture), '--channel', 'rxd', '--sample-rate', '2000000', '--baud', '19200', '--sample-offset', '1000']
    report = json.loads(subprocess.check_output(command, text=True))
    assert report['result'] == 'accepted' and report['channel'] == 'rxd' and len(report['source_sha256']) == 64
    assert report['break']['capture_start_sample'] == 1000 + (3*2_000_000 + 19_199)//19_200
    capture.write_text('sample,rxd\n0,1\n2,0\n')
    assert subprocess.run(command, capture_output=True).returncode == 2
print('sample analysis tests and CSV CLI pass')
