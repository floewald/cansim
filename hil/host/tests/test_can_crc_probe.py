"""Offline CAN CRC probe tests."""
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from can_crc_probe import crc15, decode_bits, probe


def bits(value, width):
    return [(value >> i) & 1 for i in range(width - 1, -1, -1)]


def stuff(data):
    out = []
    last = None
    count = 0
    for bit in data:
        out.append(bit)
        count = count + 1 if bit == last else 1
        last = bit
        if count == 5:
            last = 1 - bit
            out.append(last)
            count = 1
    return out


class CanCrcTests(unittest.TestCase):
    def test_standard_crc_check_vector(self):
        self.assertEqual(crc15([b for x in b'123456789' for b in bits(x, 8)]), 0x059e)

    def test_frame_and_corrupted_crc(self):
        body = [0] + bits(0x101, 11) + [0, 0, 0] + bits(8, 4)
        body += [b for x in range(8) for b in bits(x, 8)]
        frame = body + bits(crc15(body), 15)
        result = decode_bits(stuff(frame))
        self.assertEqual(result['identifier'], 0x101)
        self.assertTrue(result['crc_matches'])
        self.assertTrue(decode_bits([bool(x) for x in stuff(frame)])['crc_matches'])
        frame[-1] ^= 1
        self.assertFalse(decode_bits(stuff(frame))['crc_matches'])

    def test_rejects_bad_stuff_and_unsupported_frame(self):
        with self.assertRaisesRegex(ValueError, 'stuff'):
            decode_bits([0] * 120)
        unsupported = [0] + bits(0x101, 11) + [1, 0, 0] + bits(8, 4) + [0] * 79
        with self.assertRaisesRegex(ValueError, 'unsupported'):
            decode_bits(stuff(unsupported))

    def test_truncated_frame_is_unknown(self):
        with self.assertRaisesRegex(ValueError, 'truncated'):
            decode_bits([0, 1] * 20)

    def test_probe_reads_logic_samples(self):
        body = [0] + bits(0x101, 11) + [0, 0, 0] + bits(8, 4) + [0] * 64
        physical = stuff(body + bits(crc15(body), 15))
        physical += [1] * (140 - len(physical))
        raw = bytes(value for bit in physical for value in [8 if bit else 0] * 4)
        metadata = ('samplerate=2 MHz\nunitsize=1\ntotal probes=8\nprobe4=D3\n')
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'wave.sr'
            with zipfile.ZipFile(path, 'x') as archive:
                archive.writestr('metadata', metadata)
                archive.writestr('logic-1-1', raw)
            self.assertTrue(probe(path, 0, 2)['crc_matches'])


if __name__ == '__main__':
    unittest.main()
