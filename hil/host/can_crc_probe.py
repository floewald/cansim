"""Offline, fixed-phase CRC probe for a sampled standard DLC-8 CAN frame.

Not a CAN decoder: no bit resynchronization, analog validation or ACK verdict.
The sample position and physical channel identity are operator-supplied.
"""

import argparse
import json
import re
import zipfile
from pathlib import Path


def crc15(bits):
    crc = 0
    for bit in bits:
        feedback = ((crc >> 14) & 1) ^ bit
        crc = (crc << 1) & 0x7fff
        if feedback:
            crc ^= 0x4599
    return crc


def decode_bits(raw):
    destuffed = []
    previous = None
    run = 0
    pos = 0
    while len(destuffed) < 98:
        if pos >= len(raw):
            raise ValueError('truncated frame')
        bit = raw[pos]
        pos += 1
        if bit not in (0, 1):
            raise ValueError('invalid bit')
        if run == 5:
            if bit == previous:
                raise ValueError('invalid stuff bit')
            previous, run = bit, 1
            continue
        destuffed.append(bit)
        run = run + 1 if bit == previous else 1
        previous = bit
    if destuffed[0] != 0 or destuffed[12:15] != [0, 0, 0]:
        raise ValueError('unsupported frame format')
    def number(seq):
        return int(''.join(str(int(b)) for b in seq), 2)
    if number(destuffed[15:19]) != 8:
        raise ValueError('unsupported DLC')
    expected = crc15(destuffed[:83])
    observed = number(destuffed[83:98])
    return {'identifier': number(destuffed[1:12]), 'dlc': 8,
            'crc_calculated': f'{expected:04x}', 'crc_observed': f'{observed:04x}',
            'crc_matches': expected == observed,
            'validation': 'fixed-phase bits through CRC only'}


def probe(path, start, phase):
    if start < 0 or phase not in (0, 1, 2, 3):
        raise ValueError('invalid sample position or phase')
    end = start + phase + 4 * 139 + 1
    if end > 7_000_000:
        raise ValueError('position outside bounded prefix')
    with zipfile.ZipFile(path) as archive:
        metadata = archive.read('metadata').decode('ascii')
        if not all(x in metadata for x in ('samplerate=2 MHz\n', 'unitsize=1\n',
                                          'total probes=8\n', 'probe4=D3\n')):
            raise ValueError('unexpected capture metadata')
        names = sorted((n for n in archive.namelist() if re.fullmatch(r'logic-1-\d+', n)),
                       key=lambda n: int(n.rsplit('-', 1)[1]))
        if not names or names != [f'logic-1-{i}' for i in range(1, len(names) + 1)]:
            raise ValueError('missing or duplicate chunks')
        data = bytearray()
        for name in names:
            with archive.open(name) as stream:
                data.extend(stream.read(end - len(data)))
            if len(data) == end:
                break
        if len(data) != end:
            raise ValueError('truncated capture prefix')
    bits = [bool(data[start + phase + 4 * i] & 8) for i in range(140)]
    return {'start_sample': start, 'phase': phase, 'channel': 'D3',
            'capture_validation': 'metadata-and-prefix-only', **decode_bits(bits)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('waveform', type=Path)
    parser.add_argument('start_sample', type=int)
    args = parser.parse_args()
    for phase in (1, 2, 3):
        print(json.dumps(probe(args.waveform, args.start_sample, phase), sort_keys=True))


if __name__ == '__main__':
    main()
