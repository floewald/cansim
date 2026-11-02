"""Real ARXML -> application -> transport composition; no physical interface."""

import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock

from cansim_vector.adapters import JsonAudit, load_matrix
from cansim_vector.application import prepare, rehearse, send_once
from cansim_vector.virtual import exchange

PACKAGE = Path(__file__).resolve().parents[1]
ARXML = PACKAGE / "cansim_vector/fixtures/demo.arxml"
FD_ARXML = PACKAGE / "cansim_vector/fixtures/fd-probe.arxml"


def config():
    return {
        "schema": 1,
        "database": {
            "path": str(ARXML),
            "sha256": hashlib.sha256(ARXML.read_bytes()).hexdigest(),
        },
        "network": {
            "serial": 123456,
            "channel": 0,
            "bitrate": 500000,
            "fd": False,
            "data_bitrate": None,
        },
        "action": {
            "name": "set_target",
            "message": "ServoCommand",
            "bus": "VirtualServo",
            "signals": {"CommandTarget": 500, "CommandFlags": 1},
            "reviewed_single_frame": True,
            "brs": False,
        },
    }


class WorkflowTests(unittest.TestCase):
    def test_real_arxml_preview_and_virtual_delivery(self):
        prepared = prepare(config(), load_matrix(ARXML))
        self.assertEqual(prepared.frame.data.hex(), "f40101")
        result = rehearse(prepared, load_matrix(ARXML), exchange)
        self.assertEqual(result["mode"], "virtual")
        self.assertEqual(result["decoded"]["CommandTarget"], 500)
        self.assertEqual(result["raw"]["id"], 256)
        self.assertFalse(result["raw"]["extended"])

    def test_missing_signal_and_changed_hash_refuse(self):
        for mutation in (
            lambda c: c["action"]["signals"].pop("CommandFlags"),
            lambda c: c["database"].update(sha256="0" * 64),
        ):
            c = config()
            mutation(c)
            with self.assertRaises(ValueError):
                prepare(c, load_matrix(ARXML))

    def test_arm_and_exact_review_required_before_open_or_audit(self):
        prepared = prepare(config(), load_matrix(ARXML))
        opener, audit = Mock(), Mock()
        for token, confirm in (("wrong", True), (prepared.token, False)):
            with self.assertRaises(ValueError):
                send_once(prepared, token, confirm, opener, audit)
        opener.assert_not_called()
        audit.append.assert_not_called()

    def test_audit_failure_before_dispatch_sends_nothing_and_closes(self):
        prepared = prepare(config(), load_matrix(ARXML))
        port, audit = Mock(), Mock()
        audit.append.side_effect = [None, OSError("disk full")]
        with self.assertRaises(OSError):
            send_once(prepared, prepared.token, True, lambda *_: port, audit)
        port.send.assert_not_called()
        port.close.assert_called_once()

    def test_uncertain_send_is_not_retried_and_audited(self):
        prepared = prepare(config(), load_matrix(ARXML))
        port, audit = Mock(), Mock()
        port.send.side_effect = OSError("driver failure")
        with self.assertRaises(OSError):
            send_once(prepared, prepared.token, True, lambda *_: port, audit)
        port.send.assert_called_once()
        port.close.assert_called_once()
        self.assertIn(
            "dispatch_unknown", [c.args[0]["kind"] for c in audit.append.call_args_list]
        )

    def test_audit_is_create_new(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "audit.jsonl"
            with JsonAudit(path) as audit:
                audit.append({"kind": "example"})
            with self.assertRaises(FileExistsError):
                JsonAudit(path)
            self.assertEqual(json.loads(path.read_text())["kind"], "example")


if __name__ == "__main__":
    unittest.main()
