import sys
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from analyser_phase import measure_phase
from analyser_overlap import read_prefix


class PhaseTests(unittest.TestCase):
    def test_neighbours_and_overlap_use_sample_clock(self):
        # D5 EN, D4 ECU TX, D3 gateway RX. EN low at [3, 6).
        raw = bytes([56, 40, 56, 24, 8, 24, 56, 40, 56])
        result = measure_phase(raw, start=1, min_low=3)
        self.assertEqual(result['en_start_sample'], 3)
        self.assertEqual(result['en_end_sample'], 6)
        self.assertEqual(result['ecu_tx_low_samples'], 1)
        self.assertEqual(result['prior_ecu_low_distance_samples'], 2)
        self.assertEqual(result['next_ecu_low_distance_samples'], 1)

    def test_missing_neighbours_are_unknown_not_idle(self):
        result = measure_phase(bytes([56, 24, 24, 56]), start=1, min_low=2)
        self.assertIsNone(result['prior_ecu_low_distance_samples'])
        self.assertIsNone(result['next_ecu_low_distance_samples'])

    def test_left_censored_low_is_not_precise_exposure(self):
        # ECU TX is low before the search starts; suffix alone hides exposure.
        result = measure_phase(bytes([8, 24, 24, 56]), start=1, min_low=2)
        self.assertTrue(result['left_censored'])
        self.assertIsNone(result['en_start_sample'])
        self.assertEqual(result['observed_en_start_sample'], 1)
        self.assertIsNone(result['prior_ecu_low_distance_samples'])
        self.assertIsNone(result['ecu_tx_low_samples'])
        self.assertIsNone(result['rx_low_samples'])
        self.assertIsNone(result['en_low_samples'])
        self.assertEqual(result['observed_ecu_tx_low_samples'], 0)

    def test_cli_requires_explicit_d4_declaration(self):
        cli = Path(__file__).resolve().parents[1] / 'analyser_phase.py'
        completed = subprocess.run([sys.executable, str(cli), 'unused.sr'],
                                   capture_output=True, text=True)
        self.assertEqual(completed.returncode, 2)
        self.assertIn('--d4-role', completed.stderr)

    def test_unterminated_en_is_rejected(self):
        with self.assertRaises(ValueError):
            measure_phase(bytes([56, 24, 24]), start=1, min_low=2)

    def test_archive_mapping_and_prefix_are_verified_before_phase(self):
        header = ('samplerate=2 MHz\nunitsize=1\ntotal probes=8\n'
                  'probe4=D3\nprobe5=D4\nprobe6=D5\n')
        raw = bytes([56, 40, 56, 24, 8, 24, 56, 40, 56])
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'trace.sr'
            with zipfile.ZipFile(path, 'x') as archive:
                archive.writestr('metadata', header)
                archive.writestr('logic-1-1', raw)
            data = read_prefix(path, samples=len(raw), prefix=len(raw), require_ecu_tx=True)
            self.assertEqual(measure_phase(data, start=1, min_low=3)['ecu_tx_low_samples'], 1)
            wrong = Path(directory) / 'wrong.sr'
            with zipfile.ZipFile(wrong, 'x') as archive:
                archive.writestr('metadata', header.replace('probe5=D4', 'probe5=D6'))
                archive.writestr('logic-1-1', raw)
            with self.assertRaises(ValueError):
                read_prefix(wrong, samples=len(raw), prefix=len(raw), require_ecu_tx=True)


if __name__ == '__main__':
    unittest.main()
