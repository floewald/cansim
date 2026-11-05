"""Offline admission tests: monitor builds require explicit target parameters."""
import importlib.util
from pathlib import Path
import unittest

path = Path(__file__).resolve().parents[2] / 'tools/build.py'
spec = importlib.util.spec_from_file_location('build_profile', path)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class ProfileTest(unittest.TestCase):
    def test_monitor_requires_explicit_valid_rx(self):
        for pin in (None, -1, 29):
            with self.assertRaises(ValueError):
                module.profile('monitor', pin)
        self.assertEqual(module.profile('monitor', 4)['name'], 'gateway_monitor_rx4')

    def test_inactive_rejects_monitor_pin(self):
        with self.assertRaises(ValueError):
            module.profile('gateway', 4)
        self.assertFalse(module.profile('ecu', None)['monitor'])

if __name__ == '__main__':
    unittest.main()
