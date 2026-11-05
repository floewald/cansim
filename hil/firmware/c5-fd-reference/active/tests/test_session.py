import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

path = Path(__file__).resolve().parents[1] / 'session.py'
spec = importlib.util.spec_from_file_location('session', path)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)

class Peer:
    def __init__(self, events, name, fail=None):
        self.events, self.name, self.fail = events, name, fail
    def arm(self, seq, value, deadline):
        self.events.append(('arm', self.name))
        if self.fail == 'arm': raise TimeoutError('arm')
    def send(self, deadline):
        self.events.append(('send', self.name))
        if self.fail == 'send': raise TimeoutError('send')
    def result(self, deadline):
        if self.fail in ('result', 'result_revoke'): raise TimeoutError('result')
        return {'tx_completion': 'simulated_unknown', 'receiver_report': 'simulated_unknown'}
    def revoke(self):
        self.events.append(('revoke', self.name))
        if self.fail in ('revoke', 'result_revoke'): raise OSError('revoke')

class TestSession(unittest.TestCase):
    def test_normal_terminal_audit(self):
        events = []
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'audit'
            result = m.run(Peer(events, 'gateway'), Peer(events, 'ecu'), path, 1, 7, 2, lambda: 0,
                           audit_hook=lambda: events.append(('audit', 'durable')))
            records = [json.loads(x) for x in path.read_text().splitlines()]
            self.assertEqual(events[:4], [('audit', 'durable'), ('arm', 'ecu'), ('arm', 'gateway'), ('send', 'gateway')])
            self.assertEqual(result, records[1])
            self.assertEqual(result['gateway']['tx_completion'], 'simulated_unknown')
            self.assertEqual(result['cleanup'], {'gateway': 'ok', 'ecu': 'ok'})
            self.assertEqual(result['send_outcome'], 'uncertain')
    def test_preaudit_failure_no_mutation(self):
        events = []
        with tempfile.TemporaryDirectory() as d, self.assertRaises(OSError):
            m.run(Peer(events, 'gateway'), Peer(events, 'ecu'), Path(d) / 'missing/audit', 1, 7, 2, lambda: 0)
        self.assertEqual(events, [])
    def test_timeout_after_send_and_both_cleanup(self):
        events = []
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'audit'
            with self.assertRaises(m.SessionFailure) as caught:
                m.run(Peer(events, 'gateway', 'result'), Peer(events, 'ecu'), path, 1, 7, 2, lambda: 0)
            record = json.loads(path.read_text().splitlines()[1])
            self.assertIsInstance(caught.exception.__cause__, TimeoutError)
            self.assertEqual(record['send_outcome'], 'uncertain')
            self.assertEqual(record['cleanup'], {'gateway': 'ok', 'ecu': 'ok'})
            self.assertEqual(events.count(('send', 'gateway')), 1)
    def test_revoke_failure_is_recorded_and_raises(self):
        events = []
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'audit'
            with self.assertRaises(m.SessionFailure) as caught:
                m.run(Peer(events, 'gateway', 'revoke'), Peer(events, 'ecu'), path, 1, 7, 2, lambda: 0)
            record = json.loads(path.read_text().splitlines()[1])
            self.assertEqual(record['cleanup']['gateway'], 'error: OSError: revoke')
            self.assertEqual(record['cleanup']['ecu'], 'ok')
            self.assertEqual(caught.exception.outcome, record)
    def test_original_and_both_cleanup_errors_are_preserved(self):
        events = []
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'audit'
            with self.assertRaises(m.SessionFailure) as caught:
                m.run(Peer(events, 'gateway', 'result_revoke'), Peer(events, 'ecu', 'revoke'),
                      path, 1, 7, 2, lambda: 0)
            self.assertIsInstance(caught.exception.original, TimeoutError)
            self.assertIs(caught.exception.__cause__, caught.exception.original)
            self.assertEqual(set(caught.exception.cleanup_errors), {'gateway', 'ecu'})
            self.assertEqual(caught.exception.outcome['status'], 'failed')

    def test_terminal_audit_failure_is_not_success(self):
        events = []
        with tempfile.TemporaryDirectory() as d, patch.object(m, 'append_terminal', side_effect=OSError('disk')):
            with self.assertRaises(m.SessionFailure) as caught:
                m.run(Peer(events, 'gateway'), Peer(events, 'ecu'), Path(d) / 'audit', 1, 7, 2, lambda: 0)
            self.assertEqual(caught.exception.outcome['cleanup'], {'gateway': 'ok', 'ecu': 'ok'})
            self.assertIsInstance(caught.exception.audit_error, OSError)
    def test_failed_arm_cleans_attempted_peer_only(self):
        events = []
        with tempfile.TemporaryDirectory() as d, self.assertRaises(m.SessionFailure):
            m.run(Peer(events, 'gateway'), Peer(events, 'ecu', 'arm'), Path(d) / 'audit', 1, 7, 2, lambda: 0)
        self.assertEqual(events, [('arm', 'ecu'), ('revoke', 'ecu')])

if __name__ == '__main__': unittest.main()
