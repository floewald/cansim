import importlib.util
from pathlib import Path
import unittest
p = Path(__file__).resolve().parents[2] / 'tools/extract.py'
spec = importlib.util.spec_from_file_location('extract', p)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)

class ExtractTest(unittest.TestCase):
    def test_complete_and_raw(self):
        lines = ['I (200) c5-fd-rx: stored=1 over_capacity=0 read_errors=0 error_callbacks=0 bus_error_flags=0x0 state_transition_mask=0x0 hardware_loss=unknown',
                 'I (201) c5-fd-rx: rx=0 node_us=3 id=0x510 ide=0 rtr=0 fd=1 brs=1 esi=0 dlc=9 length=12 data=0102030405060708090a0b0c']
        result = m.extract('\n'.join(lines))
        self.assertEqual(result['records'][0]['data'], '0102030405060708090a0b0c')
        self.assertEqual(result['hardware_loss'], 'unknown')
    def test_missing_duplicate_and_partial_are_rejected(self):
        for text in ('', 'c5-fd-rx: stored=1 over_capacity=0 read_errors=0 error_callbacks=0 bus_error_flags=0x0 state_transition_mask=0x0 hardware_loss=unknown',
                     'c5-fd-rx: stored=0 over_capacity=0 read_errors=0 error_callbacks=0 bus_error_flags=0x0 state_transition_mask=0x0 hardware_loss=unknown\nc5-fd-rx: stored=0 over_capacity=0 read_errors=0 error_callbacks=0 bus_error_flags=0x0 state_transition_mask=0x0 hardware_loss=unknown'):
            with self.assertRaises(ValueError): m.extract(text)

    def test_capture_boundaries_and_invalid_fields(self):
        summary = 'c5-fd-rx: stored=1 over_capacity=0 read_errors=0 error_callbacks=0 bus_error_flags=0x0 state_transition_mask=0x0 hardware_loss=unknown'
        frame = 'c5-fd-rx: rx=0 node_us=3 id=0x510 ide=0 rtr=0 fd=1 brs=1 esi=0 dlc=9 length=12 data=0102030405060708090a0b0c'
        invalid = [frame + "\n" + summary,
                   'c5-fd-rx: rx broken\n' + summary + "\n" + frame,
                   'ESP-ROM:first\nESP-ROM:second\n' + summary + "\n" + frame, summary + "\nboot\n" + frame,
                   summary + "\n" + frame + "\nboot",
                   summary.replace('stored=1', 'stored=x') + "\n" + summary + "\n" + frame,
                   summary + "\n" + frame.replace('dlc=9', 'dlc=8'),
                   summary + "\n" + frame.replace('id=0x510', 'id=0x800'),
                   summary + "\n" + frame.replace('rtr=0', 'rtr=1'),
                   'x' * (1024 * 1024 + 1) + "\n" + summary + "\n" + frame]
        for text in invalid:
            with self.subTest(text=text[:80]), self.assertRaises(ValueError):
                m.extract(text)

if __name__ == '__main__': unittest.main()
