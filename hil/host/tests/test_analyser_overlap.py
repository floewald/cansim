import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from analyser_overlap import measure_capture, measure_prefix


class OverlapTests(unittest.TestCase):
    def test_recessive_and_dominant_rx_are_counted_during_sustained_en_low(self):
        # D5=EN, D3=CAN RX; pre-window glitch is not a sustained interval.
        raw = bytes([40, 8, 40, 40, 8, 0, 8, 40])
        result = measure_prefix(raw, start=1, min_low=3)
        self.assertEqual((result['en_start_sample'], result['en_end_sample']), (4, 7))
        self.assertEqual(result['rx_low_samples'], 1)
        self.assertEqual(result['en_low_samples'], 3)
        self.assertFalse(result['left_censored'])

    def test_search_beginning_inside_a_low_interval_is_marked_censored(self):
        result = measure_prefix(bytes([8, 8, 8, 8, 40]), start=1, min_low=3)
        self.assertTrue(result['left_censored'])

    def test_no_qualifying_or_unterminated_interval_is_unknown(self):
        for raw in (bytes([40] * 8), bytes([40, 8, 8, 8])):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                measure_prefix(raw, start=1, min_low=3)
        with self.assertRaises(ValueError): measure_prefix(bytes([40]), start=1, min_low=0)

    def test_archive_composition_requires_mapping_and_complete_chunks(self):
        header = ('[device 1]\nsamplerate=2 MHz\nunitsize=1\ntotal probes=8\n'
                  'probe4=D3\nprobe6=D5\n')
        raw = bytes([40, 40, 8, 0, 8, 40, 40, 40])
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'trace.sr'
            with zipfile.ZipFile(p, 'x') as z:
                z.writestr('metadata', header)
                z.writestr('logic-1-1', raw[:4])
                z.writestr('logic-1-2', raw[4:])
            result = measure_capture(p, samples=8, prefix=8, start=1, min_low=3)
            self.assertEqual(result['rx_low_samples'], 1)
            self.assertEqual(result['capture_validation'], 'metadata-and-prefix-only')
            with self.assertRaises(ValueError):
                measure_capture(p, samples=9, prefix=8, start=1, min_low=3)
            bad = Path(d) / 'wrong-map.sr'
            with zipfile.ZipFile(bad, 'x') as z:
                z.writestr('metadata', header.replace('probe4=D3', 'probe4=D2'))
                z.writestr('logic-1-1', raw)
            with self.assertRaises(ValueError):
                measure_capture(bad, samples=8, prefix=8, start=1, min_low=3)
