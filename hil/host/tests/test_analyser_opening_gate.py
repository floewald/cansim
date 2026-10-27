"""Exercise the real supervisor with fake time/processes; never execute tools."""

from contextlib import redirect_stdout
import io
import json
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import analyser_opening_gate as gate
from test_analyser_readiness import MISSING, OPENED, UPLOADED, clean


class SupervisorTests(unittest.TestCase):
    def exercise(self, source, *, owner_busy=False, parse_delay=0, capture_end=25, helper_end=37):
        clock = SimpleNamespace(now=0.0)
        children = []

        class Process:
            def __init__(self, command, stdout, stderr):
                self.command = command
                self.stderr = stderr
                self.pid = 100 + len(children)
                self.returncode = None
                self.signals = []
                children.append(self)

            def poll(self):
                end = capture_end if self is children[0] else helper_end
                if self.returncode is None and clock.now >= end:
                    self.returncode = 0
                return self.returncode

            def wait(self, timeout=None):
                return self.poll()

            def terminate(self):
                self.signals.append("terminate")
                self.returncode = -15

            def kill(self):
                self.signals.append("kill")
                self.returncode = -9

        def sleep(seconds):
            clock.now += seconds
            if children:
                log = source(clock.now)
                children[0].stderr.seek(0)
                children[0].stderr.truncate()
                children[0].stderr.write(log.encode())
                children[0].stderr.flush()

        original_assess = gate.assess

        def assess(*args):
            result = original_assess(*args)
            clock.now += parse_delay
            return result

        expected = ["c91957a78a69abbb2bdb800dec25f96397315b37079eeaff2514e4dc29a72aaf",
                    "20b18fc2472c080a22477e3ed78e94c216e89379c0ad24e0f7ef9f9156fed55a"]
        with tempfile.TemporaryDirectory(prefix="cansim-gate-offline-") as directory:
            root = Path(directory)
            # Only identity/OS calls are faked. Production classification and
            # helper-admission ordering remain the actual provider/consumer pair.
            with patch.object(Path, "read_bytes", return_value=b"synthetic tool"), \
                 patch.object(gate.hashlib, "sha256", side_effect=[SimpleNamespace(hexdigest=lambda value=value: value) for value in expected]), \
                 patch.object(gate.time, "monotonic", side_effect=lambda: clock.now), \
                 patch.object(gate.time, "monotonic_ns", side_effect=lambda: round(clock.now * 1e9)), \
                 patch.object(gate.time, "sleep", side_effect=sleep), \
                 patch.object(gate.subprocess, "run", return_value=SimpleNamespace(returncode=0 if owner_busy else 1, stdout="owner" if owner_busy else "", stderr="")), \
                 patch.object(gate.subprocess, "Popen", side_effect=Process), \
                 patch.object(gate, "assess", side_effect=assess), redirect_stdout(io.StringIO()):
                if owner_busy:
                    with self.assertRaisesRegex(RuntimeError, "ownership"):
                        gate.run(root, Path("/synthetic/repo"))
                else:
                    gate.run(root, Path("/synthetic/repo"))
                # Create-new receipt is the no-repeat guard even after refusal.
                with self.assertRaises(FileExistsError):
                    gate.run(root, Path("/synthetic/repo"))
            rows = [json.loads(line) for line in (root / "parent-receipts.jsonl").read_text().splitlines()]
        return children, rows

    def test_fallback_then_delayed_data_launches_exactly_one_receive_only_helper(self):
        children, rows = self.exercise(lambda now: MISSING + OPENED + UPLOADED + (clean() if now >= 2.3 else ""))
        self.assertEqual(len(children), 2)
        command = children[1].command
        self.assertEqual(command[1:-1], ["--port", "/dev/cu.usbserial-0001", "--isolated-bench", "--servo-disconnected", "--seconds", "5", "--diagnostics"])
        launched = [row for row in rows if row["kind"] == "helper_launch_enter"]
        self.assertEqual(len(launched), 1)
        self.assertGreaterEqual(launched[0]["host_monotonic_ns"], 2_300_000_000)
        self.assertLessEqual(launched[0]["host_monotonic_ns"], 5_000_000_000)
        self.assertEqual(rows[-1]["kind"], "supervisor_finished")
        self.assertTrue(rows[-1]["opening_attempted"])

    def test_fault_unresolved_or_exited_capture_never_opens(self):
        for source, end in ((lambda now: MISSING, 25),
                            (lambda now: "sr: acquisition failed\n" + clean(), 25),
                            (lambda now: clean(), 1)):
            children, rows = self.exercise(source, capture_end=end)
            self.assertEqual(len(children), 1)
            self.assertFalse(rows[-1]["opening_attempted"])
            # A capture exiting before the earliest opening ends the run before
            # readiness is even evaluated; it must still never launch a helper.
            self.assertEqual(sum(row["kind"] == "opening_refused" for row in rows), 0 if end < 2 else 1)

    def test_parsing_cannot_extend_launch_deadline(self):
        children, rows = self.exercise(lambda now: clean(), parse_delay=3.1)
        self.assertEqual(len(children), 1)
        self.assertIn("deadline", next(row["reason"] for row in rows if row["kind"] == "opening_refused"))

    def test_busy_owner_prevents_all_process_launches(self):
        children, _ = self.exercise(lambda now: clean(), owner_busy=True)
        self.assertEqual(children, [])

    def test_capture_deadline_only_terminates_owned_capture(self):
        children, rows = self.exercise(lambda now: MISSING, capture_end=100)
        self.assertEqual(len(children), 1)
        self.assertEqual(children[0].signals, ["terminate"])
        self.assertIn("capture_deadline_terminate_owned_child", [row["kind"] for row in rows])

    def test_uncertain_serial_owner_is_not_killed_or_retried(self):
        children, rows = self.exercise(lambda now: clean(), helper_end=100)
        self.assertEqual(len(children), 2)
        self.assertEqual(children[1].signals, [])
        self.assertEqual(rows[-1]["kind"], "helper_deadline_ownership_uncertain_NOT_KILLED")


if __name__ == "__main__":
    unittest.main()
