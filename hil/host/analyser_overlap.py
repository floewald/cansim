"""Offline D5 EN / D3 CAN-RX overlap measurement; never opens hardware.

Samples are logic thresholds, not analog voltage, decoded frames, or causes.
The bounded search finds the first sustained low after one second; an earlier
glitch or an already-low signal can precede the selected interval.
"""

import argparse
import json
import re
import zipfile
from pathlib import Path

EN = bytes(bool(value & 32) for value in range(256))
CAN_RX = bytes(bool(value & 8) for value in range(256))


def measure_prefix(raw, *, start, min_low):
    if start < 0 or min_low <= 0 or start >= len(raw):
        raise ValueError('invalid search bounds')
    en = raw.translate(EN)
    begin = en.find(b'\x00' * min_low, start)
    end = en.find(b'\x01', begin + min_low) if begin >= 0 else -1
    if begin < 0 or end < 0:
        raise ValueError('sustained EN interval missing or unterminated')
    rx_low = raw[begin:end].translate(CAN_RX).count(0)
    return {'en_start_sample': begin, 'en_end_sample': end,
            'en_low_samples': end - begin, 'rx_low_samples': rx_low,
            'left_censored': begin == 0 or en[begin - 1] == 0}


def read_prefix(path, *, rate=2_000_000, samples=30_000_000, prefix=7_000_000,
                require_ecu_tx=False):
    with zipfile.ZipFile(path) as archive:
        metadata = archive.read('metadata').decode('ascii')
        if not all(item in metadata for item in ('samplerate=2 MHz\n', 'unitsize=1\n',
                'total probes=8\n', 'probe4=D3\n', 'probe6=D5\n')) or rate != 2_000_000:
            raise ValueError('unexpected samplerate or channel metadata')
        if require_ecu_tx and 'probe5=D4\n' not in metadata:
            raise ValueError('unexpected ECU TX channel metadata')
        names = sorted((n for n in archive.namelist() if re.fullmatch(r'logic-1-\d+', n)),
                       key=lambda n: int(n.rsplit('-', 1)[1]))
        if (not names or names != [f'logic-1-{i}' for i in range(1, len(names) + 1)]
                or sum(archive.getinfo(n).file_size for n in names) != samples
                or not 0 < prefix <= samples):
            raise ValueError('missing, duplicate or incomplete capture chunks')
        data = bytearray()
        for name in names:
            with archive.open(name) as stream:
                data.extend(stream.read(prefix - len(data)))
            if len(data) == prefix:
                break
        if len(data) != prefix:
            raise ValueError('capture prefix incomplete')
    return bytes(data)


def measure_capture(path, *, rate=2_000_000, samples=30_000_000, prefix=7_000_000,
                    start=2_000_000, min_low=20):
    data = read_prefix(path, rate=rate, samples=samples, prefix=prefix)
    return {'capture_validation': 'metadata-and-prefix-only',
            'sample_rate_hz': rate, 'search_start_sample': start,
            'minimum_low_samples': min_low, **measure_prefix(data, start=start, min_low=min_low)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('waveform', type=Path, nargs='+', help='saved sigrok waveform(s), no hardware')
    args = parser.parse_args()
    if len(args.waveform) > 256:
        parser.error('at most 256 waveforms per invocation')
    for path in args.waveform:
        print(json.dumps({'waveform': str(path), **measure_capture(path)}, sort_keys=True))


if __name__ == '__main__':
    main()
