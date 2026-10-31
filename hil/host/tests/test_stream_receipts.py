import sys
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stream_receipts import Receipts


class StreamReceiptsTests(unittest.TestCase):
    def test_complete_stream_retains_raw_offsets_and_receipt_clock(self):
        r = Receipts(5, 100)
        r.accept(b'abc', 120)
        r.accept(b'de', 150)
        self.assertEqual(r.finish()['events'], [
            {'offset': 0, 'bytes': 3, 'host_ns_from_start': 20},
            {'offset': 3, 'bytes': 2, 'host_ns_from_start': 50},
        ])

    def test_incomplete_overrun_and_invalid_clock_are_not_complete(self):
        r = Receipts(5, 100)
        r.accept(b'abc', 120)
        with self.assertRaisesRegex(ValueError, 'incomplete'): r.finish()
        with self.assertRaisesRegex(ValueError, 'overrun'): r.accept(b'def', 130)
        with self.assertRaisesRegex(ValueError, 'clock'): r.accept(b'd', 119)
        with self.assertRaisesRegex(ValueError, 'empty'): r.accept(b'', 130)

    def test_resource_bounds(self):
        for n in (0, -1, True, 4_000_001):
            with self.subTest(n=n), self.assertRaises(ValueError): Receipts(n, 0)
        with self.assertRaises(ValueError): Receipts(1, -1)

    def test_real_cli_records_bytes_and_refuses_truncated_stream(self):
        script = Path(__file__).resolve().parents[1] / 'stream_receipts.py'
        with tempfile.TemporaryDirectory() as directory:
            raw, report = Path(directory) / 'raw', Path(directory) / 'report'
            command = [sys.executable, str(script), '--bytes', '4', '--raw', str(raw),
                       '--report', str(report)]
            complete = subprocess.run(command, input=b'abcd', capture_output=True)
            self.assertEqual(complete.returncode, 0, complete.stderr)
            self.assertEqual(raw.read_bytes(), b'abcd')
            self.assertEqual(json.loads(report.read_text())['bytes'], 4)
            raw2, report2 = Path(directory) / 'raw2', Path(directory) / 'report2'
            partial = subprocess.run([sys.executable, str(script), '--bytes', '4', '--raw', str(raw2),
                                      '--report', str(report2)], input=b'abc', capture_output=True)
            self.assertNotEqual(partial.returncode, 0)
            self.assertEqual(raw2.read_bytes(), b'abc')
            self.assertFalse(report2.exists())
            raw3, report3 = Path(directory) / 'raw3', Path(directory) / 'report3'
            excess = subprocess.run([sys.executable, str(script), '--bytes', '4', '--raw', str(raw3),
                                     '--report', str(report3)], input=b'abcdef', capture_output=True)
            self.assertNotEqual(excess.returncode, 0)
            self.assertEqual(raw3.read_bytes(), b'abcd')
            self.assertFalse(report3.exists())
            raw4 = Path(directory) / 'raw4'
            existing = subprocess.run([sys.executable, str(script), '--bytes', '4', '--raw', str(raw4),
                                       '--report', str(report)], input=b'abcd', capture_output=True)
            self.assertNotEqual(existing.returncode, 0)
            self.assertEqual(raw4.read_bytes(), b'abcd')
            self.assertEqual(json.loads(report.read_text())['bytes'], 4)


if __name__ == '__main__':
    unittest.main()
