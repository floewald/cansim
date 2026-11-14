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

class ReceiveProfileTest(unittest.TestCase):
    def test_receive_is_explicit_gateway_only_and_cannot_mix_profiles(self):
        self.assertEqual(module.profile('gateway', None, receive=True)['name'], 'gateway_receive')
        for role in ('ecu', 'monitor'):
            with self.assertRaises(ValueError):
                module.profile(role, None, receive=True)
        with self.assertRaises(ValueError):
            module.profile('gateway', None, receive=True, bench=True)
        self.assertEqual(module.profile('gateway', None)['name'], 'gateway')

class TelemetryProfileTest(unittest.TestCase):
    def test_telemetry_is_separate_ecu_only(self):
        self.assertEqual(module.profile('ecu', None, telemetry=True)['name'], 'ecu_telemetry')
        for role in ('gateway', 'monitor'):
            with self.assertRaises(ValueError): module.profile(role, None, telemetry=True)
        for flag in ('bench', 'receive'):
            with self.assertRaises(ValueError): module.profile('ecu', None, telemetry=True, **{flag: True})
        with self.assertRaises(ValueError): module.profile('ecu', 5, telemetry=True)

if __name__ == '__main__':
    unittest.main()
