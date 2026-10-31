import json
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import r5_campaign as campaign


def waveform(path, data, rate=100):
    with zipfile.ZipFile(path, 'x') as z:
        z.writestr('metadata', f'[device 1]\nsamplerate={rate} Hz\nunitsize=1\ntotal probes=8\n' +
                   ''.join(f'probe{i+1}=D{i}\n' for i in range(8)))
        z.writestr('logic-1-1', bytes(data))


class EvidenceTests(unittest.TestCase):
    def test_launch_delay_gate_rechecks_and_uses_bounded_schedule(self):
        self.assertEqual([campaign.pilot_delay_ms(n) for n in (1, 2, 3)], [0, 37, 74])
        for invalid in (0, 21, True):
            with self.assertRaises(ValueError): campaign.pilot_delay_ms(invalid)
        class Clock:
            now = 2.0
            def read(self): return self.now
            def sleep(self, amount): self.now += amount
        clock = Clock()
        checks = []
        campaign.wait_launch_delay(0.074, start=0, monotonic=clock.read,
            sleep=clock.sleep, inspect=lambda elapsed: checks.append(elapsed) or 'ready')
        self.assertGreaterEqual(clock.now, 2.074)
        self.assertGreaterEqual(len(checks), 3)

    def test_launch_delay_refuses_source_failure_or_stale_gate(self):
        class Clock:
            now = 2.0
            def read(self): return self.now
            def sleep(self, amount): self.now += amount
        for state in ('refuse', 'wait'):
            clock = Clock()
            calls = []
            def inspect(elapsed):
                calls.append(elapsed)
                return 'ready' if len(calls) == 1 else state
            with self.subTest(state=state), self.assertRaises(ValueError):
                campaign.wait_launch_delay(0.05, start=0, monotonic=clock.read,
                                           sleep=clock.sleep, inspect=inspect)
        clock = Clock()
        clock.now = 4.99
        with self.assertRaises(ValueError):
            campaign.wait_launch_delay(0.1, start=0, monotonic=clock.read,
                                       sleep=clock.sleep, inspect=lambda _: 'ready')
        clock.now = 4.99
        def slow_inspect(_):
            clock.now += 0.02
            return 'ready'
        with self.assertRaises(ValueError):
            campaign.wait_launch_delay(0, start=0, monotonic=clock.read,
                                       sleep=clock.sleep, inspect=slow_inspect)

    def test_physical_attempt_never_launches_after_gate_or_ownership_loss(self):
        class Capture:
            pid, returncode = 1, None
            def poll(self): return self.returncode
            def wait(self, timeout=None):
                self.returncode = 0
                return 0
        class Decision:
            def __init__(self, state): self.state, self.reason = state, 'synthetic'
        for failure in ('source_refused', 'partial_log', 'capture_exit', 'owner'):
            with self.subTest(failure=failure), tempfile.TemporaryDirectory() as d:
                states = [Decision('ready'), Decision('refuse' if failure in ('source_refused', 'capture_exit') else
                                                     'wait' if failure == 'partial_log' else 'ready')]
                capture = Capture()
                if failure == 'capture_exit':
                    capture.poll = unittest.mock.Mock(side_effect=[None, 0, 0])
                owners = [None, ValueError('occupied')] if failure == 'owner' else [None]
                with patch.object(campaign, 'require_free_ports', side_effect=owners), \
                     patch.object(campaign, 'check_identity'), \
                     patch.object(campaign.shutil, 'disk_usage', return_value=type('Disk', (), {'free': 10**9})()), \
                     patch.object(campaign, 'assess', side_effect=states) as assessment, \
                     patch.object(campaign.subprocess, 'Popen', return_value=capture) as popen:
                    with self.assertRaises(ValueError):
                        campaign.physical_attempt(Path(d), 1, sigrok=Path('/fake/sigrok'),
                            observer=Path('/fake/observer'), connection='1.4', sigrok_hash='a'*64,
                            observer_hash='b'*64, launch_delay_ms=0)
                    self.assertEqual(popen.call_count, 1)  # Capture only: no serial owner.
                    if failure == 'capture_exit':
                        self.assertTrue(assessment.call_args.args[2])

    def test_both_r6_profiles_require_identical_tx_scan(self):
        self.assertTrue(campaign.requires_uart_scan('r6'))
        self.assertTrue(campaign.requires_uart_scan('r6-panic'))
        self.assertTrue(campaign.requires_uart_scan('r6-panic-failure-only'))
        self.assertTrue(campaign.requires_uart_scan('r6-panic-no-driver-marker'))
        self.assertFalse(campaign.requires_uart_scan('r5'))
        with self.assertRaises(ValueError): campaign.requires_uart_scan('unknown')

    def test_r6_attempts_both_refuse_a_decoded_reset(self):
        class Capture:
            pid, returncode = 1, None
            def poll(self): return self.returncode
            def wait(self, timeout=None):
                self.returncode = 0
                return 0
        class Helper:
            pid = 2
            def wait(self, timeout=None): return 0
        class Decision:
            state, reason = 'ready', 'test'
        class Decoded:
            returncode, stderr = 0, b''
            stdout = ''.join(f'{i*20}-{i*20+19} uart-1: {b:02X}\n'
                             for i, b in enumerate(b'rst:0x8')).encode()
        for profile in ('r6', 'r6-panic', 'r6-panic-failure-only', 'r6-panic-no-driver-marker'):
            with self.subTest(profile=profile), tempfile.TemporaryDirectory() as d:
                root = Path(d)
                with patch.object(campaign, 'require_free_ports'), patch.object(campaign, 'check_identity'), \
                     patch.object(campaign.shutil, 'disk_usage', return_value=type('Disk', (), {'free': 10**9})()), \
                     patch.object(campaign, 'assess', return_value=Decision()), \
                     patch.object(campaign, 'assess_source', return_value=Decision()), \
                     patch.object(campaign, 'verify_waveform', return_value={'driver_marker_high_samples': 0}), \
                     patch.object(campaign.subprocess, 'Popen', side_effect=[Capture(), Helper()]), \
                     patch.object(campaign.subprocess, 'run', return_value=Decoded()) as decode:
                    with self.assertRaisesRegex(ValueError, 'panic or reset'):
                        campaign.physical_attempt(root, 1, sigrok=Path('/fake/sigrok'),
                            observer=Path('/fake/observer'), connection='1.4',
                            sigrok_hash='a' * 64, observer_hash='b' * 64, profile=profile)
                    self.assertEqual(decode.call_count, 1)

    def test_uart_scan_refuses_panic_reset_text_and_invalid_annotations(self):
        def annotations(data):
            return ''.join(f'{i*20}-{i*20+19} uart-1: {b:02X}\n' for i, b in enumerate(data))
        campaign.verify_uart_annotations(annotations(b'\x02\x01\x00'), 30000000)
        for data in (b'\x02Guru Meditation Error\x00', b'rst:0x8 (TG1WDT_SYS_RESET)',
                     b'Backtrace: 0x40000000', b'Core  0 register dump:'):
            with self.subTest(data=data), self.assertRaises(ValueError):
                campaign.verify_uart_annotations(annotations(data), 30000000)
        for text in ('unexpected annotation\n', '30000000-30000001 uart-1: 01\n', ''):
            with self.subTest(text=text), self.assertRaises(ValueError):
                campaign.verify_uart_annotations(text, 30000000)
    def test_manifest_profile_mismatch_refuses_before_hardware(self):
        base = {'profile': 'rust-physical-guarded', 'source_bound': True,
                'diagnostic_breadcrumbs': {'enabled': True, 'failure_gpio': 32,
                                           'driver_interval_gpio': 33}}
        campaign.validate_manifest_profile(base, 'r5')
        with self.assertRaises(ValueError): campaign.validate_manifest_profile(base, 'r6')
        base['diagnostic_breadcrumbs']['raw_substages'] = True
        campaign.validate_manifest_profile(base, 'r6')
        with self.assertRaises(ValueError): campaign.validate_manifest_profile(base, 'r5')
        base['panic_uart'] = True
        with self.assertRaises(ValueError): campaign.validate_manifest_profile(base, 'r6')
        campaign.validate_manifest_profile(base, 'r6-panic')
        with self.assertRaises(ValueError): campaign.validate_manifest_profile(base, 'r6-panic-failure-only')
        base['diagnostic_breadcrumbs']['failure_only'] = True
        campaign.validate_manifest_profile(base, 'r6-panic-failure-only')
        with self.assertRaises(ValueError): campaign.validate_manifest_profile(base, 'r6-panic')
        base['diagnostic_breadcrumbs']['failure_only'] = False
        with self.assertRaises(ValueError): campaign.validate_manifest_profile(base, 'r6-panic-no-driver-marker')
        base['diagnostic_breadcrumbs']['driver_marker_enabled'] = False
        campaign.validate_manifest_profile(base, 'r6-panic-no-driver-marker')
        with self.assertRaises(ValueError): campaign.validate_manifest_profile(base, 'r6-panic')
        base['diagnostic_breadcrumbs']['driver_marker_enabled'] = True
        base['panic_uart'] = False
        with self.assertRaises(ValueError): campaign.validate_manifest_profile(base, 'r6-panic')
    def test_full_capture_requires_heartbeat_and_no_failure_marker(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'wave.sr'
            waveform(p, ([0] * 10 + [64] * 10) * 10)
            result = campaign.verify_waveform(p, 200, 100, max_gap_seconds=0.5)
            self.assertEqual(result['samples'], 200)
            self.assertEqual(result['heartbeat_edges'], 19)
            self.assertEqual(result['driver_marker_high_samples'], 0)

    def test_driver_marker_samples_are_reported_but_not_a_failure_latch(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'wave.sr'
            waveform(p, ([16] * 10 + [64] * 10) * 10)
            result = campaign.verify_waveform(p, 200, 100, max_gap_seconds=0.5)
            self.assertEqual(result['driver_marker_high_samples'], 100)
            self.assertFalse(result['failure_marker_high'])

    def test_ecu_txd_role_requires_activity_and_marker_off_profile(self):
        campaign.verify_d4_policy('r6-panic-no-driver-marker', 'ecu-txd', {'d4_edges': 1})
        for result in ({}, {'d4_edges': 0}, {'d4_edges': -1}, {'d4_edges': True}):
            with self.subTest(result=result), self.assertRaises(ValueError):
                campaign.verify_d4_policy('r6-panic-no-driver-marker', 'ecu-txd', result)
        with self.assertRaises(ValueError):
            campaign.verify_d4_policy('r6-panic', 'ecu-txd', {'d4_edges': 10})
        self.assertEqual(campaign.d4_scope_label('gateway-gpio33'), 'GPIO33')
        self.assertEqual(campaign.d4_scope_label('ecu-txd'), 'ECU CAN TXD')
        with self.assertRaises(ValueError): campaign.d4_scope_label('unknown')
        self.assertEqual(campaign.capture_mapping('ecu-txd'), {
            'D0': 'gateway UART TX', 'D1': 'gateway UART RX',
            'D2': 'gateway CAN TXD', 'D3': 'gateway CAN RXD', 'D4': 'ECU CAN TXD',
            'D5': 'EN', 'D6': 'GPIO26', 'D7': 'GPIO32'})
        self.assertEqual(campaign.capture_mapping('gateway-gpio33')['D4'], 'GPIO33')

    def test_d4_edges_include_chunk_boundary_without_double_count(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'wave.sr'
            with zipfile.ZipFile(p, 'x') as z:
                z.writestr('metadata', '[device 1]\nsamplerate=100 Hz\nunitsize=1\ntotal probes=8\n' +
                           ''.join(f'probe{i+1}=D{i}\n' for i in range(8)))
                z.writestr('logic-1-1', bytes([0] * 5 + [64] * 5))
                z.writestr('logic-1-2', bytes([16] * 5 + [16 | 64] * 5))
            result = campaign.verify_waveform(p, 20, 100, max_gap_seconds=0.2)
            self.assertEqual(result['d4_edges'], 1)
            self.assertEqual(result['d4_high_samples'], 10)

    def test_ecu_txd_attempt_returns_role_neutral_evidence(self):
        class Capture:
            pid, returncode = 1, None
            def poll(self): return self.returncode
            def wait(self, timeout=None):
                self.returncode = 0
                return 0
        class Helper:
            pid = 2
            def wait(self, timeout=None): return 0
        class Decision:
            state, reason = 'ready', 'test'
        class Decoded:
            returncode, stderr, stdout = 0, b'', b'0-19 uart-1: 02\n'
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / 'host').mkdir()
            (root / 'host/observation.json').write_text('{"frames":"37"}')
            (root / 'host/serial.diag').write_text('synthetic')
            wave = {'samples': 30000000, 'sample_rate_hz': 2000000,
                    'heartbeat_edges': 2, 'failure_marker_high': False,
                    'd4_edges': 7, 'd4_high_samples': 9, 'driver_marker_high_samples': 9}
            with patch.object(campaign, 'require_free_ports'), patch.object(campaign, 'check_identity'), \
                 patch.object(campaign.shutil, 'disk_usage', return_value=type('Disk', (), {'free': 10**9})()), \
                 patch.object(campaign, 'assess', return_value=Decision()), \
                 patch.object(campaign, 'assess_source', return_value=Decision()), \
                 patch.object(campaign, 'verify_waveform', return_value=wave), \
                 patch.object(campaign, 'verify_observation'), \
                 patch.object(campaign.subprocess, 'Popen', side_effect=[Capture(), Helper()]), \
                 patch.object(campaign.subprocess, 'run', return_value=Decoded()):
                result = campaign.physical_attempt(root, 1, sigrok=Path('/fake/sigrok'),
                    observer=Path('/fake/observer'), connection='1.4', sigrok_hash='a' * 64,
                    observer_hash='b' * 64, profile='r6-panic-no-driver-marker', d4_role='ecu-txd')
            self.assertEqual(result['d4_role'], 'ecu-txd')
            self.assertEqual(result['d4_edges'], 7)
            self.assertNotIn('driver_marker_high_samples', result)

    def test_no_driver_marker_profile_rejects_static_or_pulsed_high(self):
        campaign.verify_driver_marker_policy('r6-panic-no-driver-marker', {'driver_marker_high_samples': 0})
        for high_samples in (1, 200):
            with self.subTest(high_samples=high_samples), self.assertRaises(ValueError):
                campaign.verify_driver_marker_policy('r6-panic-no-driver-marker', {'driver_marker_high_samples': high_samples})
        campaign.verify_driver_marker_policy('r6-panic', {'driver_marker_high_samples': 200})
        with self.assertRaises(ValueError):
            campaign.verify_driver_marker_policy('r6-panic-no-driver-marker', {})

    def test_incomplete_stale_or_failure_marker_refuses(self):
        for data, samples in [([0, 64] * 99, 200), ([0] * 200, 200),
                              ([128, 64] * 100, 200)]:
            with self.subTest(data=data[:2]), tempfile.TemporaryDirectory() as d:
                p = Path(d) / 'wave.sr'
                waveform(p, data)
                with self.assertRaises(ValueError):
                    campaign.verify_waveform(p, samples, 100, max_gap_seconds=0.5)

    def test_channel_map_mismatch_is_not_interpreted_as_heartbeat(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'wave.sr'
            with zipfile.ZipFile(p, 'x') as z:
                z.writestr('metadata', '[device 1]\nsamplerate=100 Hz\nunitsize=1\ntotal probes=8\n' +
                           ''.join(f'probe{i+1}={"D7" if i == 6 else f"D{i}"}\n' for i in range(8)))
                z.writestr('logic-1-1', bytes([0, 64] * 100))
            with self.assertRaisesRegex(ValueError, 'metadata'):
                campaign.verify_waveform(p, 200, 100)

    def test_final_receipt_must_have_confirmed_stop_frames_and_complete_raw(self):
        good = {'schema': 'cansim-same-open-observation-v1', 'ok': True, 'source_ok': True, 'source_state': 'Stopped',
                'stop_confirmed': True, 'frames': '1', 'omitted_records': 0,
                'omitted_bytes': 0, 'raw_export_error': None, 'archive_export_error': None,
                'last_frame_to_stop_us': 300000, 'source_first_fault': None, 'run_error': None,
                'no_motor_command': True, 'no_reopen': True, 'diagnostic': {'status': 'not_requested'}}
        raw = ('cansim-serial-diagnostic-v1\nclock=host-monotonic-us-from-wrapper-creation device-receipt=unknown\n'
               'limits events=4096 bytes=65536 us=30000000\nretained events=2 bytes=2 truncation=None\n'
               '1 1 2 write ok:1 00\n2 3 4 read ok:1 00\n')
        campaign.verify_observation(good, raw)
        for key, value in [('ok', False), ('frames', '0'), ('source_state', 'Failed'),
                           ('stop_confirmed', False), ('omitted_records', 1),
                           ('last_frame_to_stop_us', 1000001), ('last_frame_to_stop_us', None)]:
            bad = dict(good, **{key: value})
            with self.subTest(key=key), self.assertRaises(ValueError):
                campaign.verify_observation(bad, raw)
        with self.assertRaises(ValueError):
            campaign.verify_observation(good, raw.replace('truncation=None', 'truncation=Limit'))
        with self.assertRaises(ValueError):
            campaign.verify_observation(good, raw.rsplit('\n', 2)[0] + '\n')

    def test_first_failure_stops_next_opening_and_preserves_receipts(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            called = []
            def attempt(path, number):
                called.append(number)
                if number == 2:
                    raise ValueError('early capture exit')
                return {'samples': 30000000, 'sample_rate_hz': 2000000, 'heartbeat_edges': 10,
                        'failure_marker_high': False, 'frames': '1'}
            result = campaign.run_campaign(root, attempt, seconds=3600, max_attempts=10,
                                           monotonic=lambda: 1.0)
            self.assertEqual(called, [1, 2])
            self.assertEqual(result['status'], 'stopped_on_failure')
            self.assertEqual(result['attempts'], 2)
            rows = [json.loads(x) for x in (root / 'campaign.jsonl').read_text().splitlines()]
            self.assertEqual(rows[-1]['reason'], 'early capture exit')

    def test_unvalidated_attempt_result_is_not_a_pass(self):
        with tempfile.TemporaryDirectory() as d:
            called = []
            def bad(_path, number):
                called.append(number)
                return {'ok': False}
            result = campaign.run_campaign(Path(d), bad, seconds=1, max_attempts=5,
                                           monotonic=lambda: 1.0)
            self.assertEqual(result['status'], 'stopped_on_failure')
            self.assertEqual(called, [1])

    def test_interruption_records_ownership_unknown_and_never_starts_next(self):
        with tempfile.TemporaryDirectory() as d:
            called = []
            def interrupted(_path, number):
                called.append(number)
                raise KeyboardInterrupt()
            with self.assertRaises(KeyboardInterrupt):
                campaign.run_campaign(Path(d), interrupted, seconds=3600, max_attempts=10)
            self.assertEqual(called, [1])
            self.assertIn('interrupted_ownership_unknown', (Path(d) / 'campaign.jsonl').read_text())

    def test_early_capture_exit_during_observer_is_not_accepted(self):
        class Child:
            def __init__(self, capture):
                self.capture = capture
                self.waited = False
                self.pid = 123
            def poll(self):
                return 0 if self.capture and helper.waited else None
            def wait(self, timeout=None):
                self.waited = True
                return 0
            def terminate(self):
                raise AssertionError('already exited capture should not be terminated')
        helper = Child(False)
        capture = Child(True)
        class Decision:
            state = 'ready'
            reason = 'test'
        with tempfile.TemporaryDirectory() as d, \
             patch.object(campaign, 'require_free_ports'), \
             patch.object(campaign, 'check_identity'), \
             patch.object(campaign.shutil, 'disk_usage', return_value=type('Disk', (), {'free': 10**9})()), \
             patch.object(campaign, 'assess', return_value=Decision()), \
             patch.object(campaign.subprocess, 'Popen', side_effect=[capture, helper]):
            with self.assertRaisesRegex(ValueError, 'capture ended before observer'):
                campaign.physical_attempt(Path(d), 1, sigrok=Path('/fake/sigrok'),
                                          observer=Path('/fake/observer'), connection='1.4',
                                          sigrok_hash='a' * 64, observer_hash='b' * 64)

    def test_failed_observer_preserves_capture_and_stops_campaign(self):
        class Capture:
            pid = 1
            returncode = None
            def poll(self):
                return self.returncode
            def wait(self, timeout=None):
                self.returncode = 0
                return 0
        class Helper:
            pid = 2
            def wait(self, timeout=None):
                return 1
        class Decision:
            state, reason = 'ready', 'test'
        capture = Capture()
        with tempfile.TemporaryDirectory() as d, \
             patch.object(campaign, 'require_free_ports'), patch.object(campaign, 'check_identity'), \
             patch.object(campaign.shutil, 'disk_usage', return_value=type('Disk', (), {'free': 10**9})()), \
             patch.object(campaign, 'assess', return_value=Decision()), \
             patch.object(campaign.subprocess, 'Popen', side_effect=[capture, Helper()]) as popen:
            def attempt(path, number):
                return campaign.physical_attempt(path, number, sigrok=Path('/fake/sigrok'),
                                                 observer=Path('/fake/observer'), connection='1.4',
                                                 sigrok_hash='a' * 64, observer_hash='b' * 64)
            result = campaign.run_campaign(Path(d), attempt, seconds=3600, max_attempts=10)
            self.assertEqual(result['status'], 'stopped_on_failure')
            self.assertEqual(result['attempts'], 1)
            self.assertEqual(popen.call_count, 2)
            rows = (Path(d) / 'attempt-0001/process.jsonl').read_text()
            self.assertIn('capture_preserved_after_failure', rows)

    def test_complete_fake_children_compose_with_real_waveform_and_receipt_verifiers(self):
        class Capture:
            pid, returncode = 1, None
            def poll(self): return self.returncode
            def wait(self, timeout=None):
                self.returncode = 0
                return 0
        class Helper:
            pid = 2
            def wait(self, timeout=None): return 0
        class Decision:
            state, reason = 'ready', 'test'
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            def launch(command, **_):
                if '--driver' in command:
                    waveform(root / 'waveform.sr', (bytes(200000) + bytes([64]) * 200000) * 75, 2000000)
                    return Capture()
                host = root / 'host'
                host.mkdir()
                summary = {'schema': 'cansim-same-open-observation-v1', 'ok': True, 'source_ok': True,
                           'source_state': 'Stopped', 'stop_confirmed': True, 'frames': '2',
                           'omitted_records': 0, 'omitted_bytes': 0, 'raw_export_error': None,
                           'archive_export_error': None, 'last_frame_to_stop_us': 100,
                           'source_first_fault': None, 'run_error': None, 'no_motor_command': True,
                           'no_reopen': True, 'diagnostic': {'status': 'not_requested'}}
                (host / 'observation.json').write_text(json.dumps(summary))
                (host / 'serial.diag').write_text('cansim-serial-diagnostic-v1\nclock=test\nlimits=test\n'
                    'retained events=2 bytes=2 truncation=None\n1 1 2 write ok:1 00\n2 3 4 read ok:1 00\n')
                return Helper()
            with patch.object(campaign, 'require_free_ports'), patch.object(campaign, 'check_identity'), \
                 patch.object(campaign.shutil, 'disk_usage', return_value=type('Disk', (), {'free': 10**9})()), \
                 patch.object(campaign, 'assess', return_value=Decision()), \
                 patch.object(campaign, 'assess_source', return_value=Decision()), \
                 patch.object(campaign.subprocess, 'Popen', side_effect=launch):
                result = campaign.physical_attempt(root, 1, sigrok=Path('/fake/sigrok'),
                                                   observer=Path('/fake/observer'), connection='1.4',
                                                   sigrok_hash='a' * 64, observer_hash='b' * 64)
            self.assertEqual(result['samples'], 30000000)
            self.assertEqual(result['frames'], '2')


if __name__ == '__main__':
    unittest.main()
