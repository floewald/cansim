"""Synthetic pair-verification boundaries. No physical tools are executed."""

from copy import deepcopy
from pathlib import Path
import json
import hashlib
import os
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import analyser_pair_verification as verification
from analyser_pair_verification import verify_source, verify_summary, host_bytes, verify_supervisor
import paired_analyser_check as wrapper
from test_analyser_readiness import MISSING, OPENED, UPLOADED, clean


def analysis():
    return dict(complete=True, samples=50_000_000, expectedSamples=50_000_000,
                rateHzNominal=2_000_000, transferReceipts=10,
                nonCompletedTransfers=[], zeroLengthTransfers=0,
                concerns=[MISSING.rstrip()])


class SourceVerificationTests(unittest.TestCase):
    def test_completed_fallback_passes_without_erasing_original_concerns(self):
        original = analysis()
        before = deepcopy(original)
        result = verify_source(original, MISSING + OPENED + UPLOADED + clean())
        self.assertEqual(original, before)
        self.assertEqual(result["raw_concerns"], original["concerns"])
        self.assertEqual(result["source_classification"], "ready")

    def test_empty_concern_projection_cannot_hide_error_in_actual_log(self):
        original = analysis()
        original["concerns"] = []
        with self.assertRaises(ValueError):
            verify_source(original, clean() + "sr: acquisition failed\n")

    def test_incomplete_or_bad_acquisition_is_never_accepted(self):
        for key, value in (("complete", False), ("samples", 49_999_999),
                           ("expectedSamples", 1), ("rateHzNominal", 20_000),
                           ("nonCompletedTransfers", ["error"]),
                           ("zeroLengthTransfers", 1), ("transferReceipts", 9)):
            original = analysis()
            original[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                verify_source(original, MISSING + OPENED + UPLOADED + clean())


SUMMARY = "-> Discover request=1 LocallyAccepted\n-> Start request=99 LocallyAccepted\n-> Stop request=100 LocallyAccepted\nResult: state=Stopped, frames=60, Stop confirmed=true, fault=None, omitted records/bytes=0/0\n"
DIAG = "adapter-original-io:\ncansim-serial-diagnostic-v1\nretained events=2 bytes=2 truncation=None\n1 0 1 read ok:1 aa\n2 2 3 write ok:1 bb\nexport=finished\n"


def receipts():
    return [dict(kind=kind, returncode=0, opening_attempted=True) for kind in
            ("capture_launch_enter", "capture_launch_return", "helper_launch_enter", "helper_launch_return",
             "capture_wait_return", "helper_wait_return", "supervisor_finished")]


class PairVerificationTests(unittest.TestCase):
    def test_summary_refuses_control_retry_fault_and_omissions(self):
        self.assertEqual(verify_summary(SUMMARY), 60)
        for bad in (SUMMARY + "-> Arm request=2 LocallyAccepted\n", SUMMARY + SUMMARY,
                    SUMMARY.replace("true", "false"), SUMMARY.replace("fault=None", "fault=watchdog"),
                    SUMMARY.replace("bytes=0/0", "bytes=1/0"), SUMMARY.replace("frames=60", "frames=0")):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                verify_summary(bad)

    def test_diagnostics_refuse_truncation_bad_bytes_and_failed_writes(self):
        self.assertEqual(host_bytes(DIAG), (b"\xaa", [b"\xbb"]))
        for bad in (DIAG.replace("truncation=None", "truncation=TimeLimit"),
                    DIAG.replace("export=finished", "export=pending"),
                    DIAG.replace("read ok:1", "read ok:2"),
                    DIAG.replace("write ok:1 bb", "write error:BrokenPipe:None -")):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                host_bytes(bad)

    def test_supervisor_must_show_one_successful_completed_opening(self):
        verify_supervisor(receipts())
        for bad in (receipts()[1:], receipts() + receipts(),
                    [dict(row, returncode=1) for row in receipts()],
                    receipts() + [dict(kind="opening_refused")]):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                verify_supervisor(bad)

    def test_real_verifier_compares_both_lanes_and_rejects_warning_or_mismatch(self):
        with tempfile.TemporaryDirectory(prefix="cansim-pair-offline-") as name:
            root = Path(name)
            (root / "analyser.log").write_text(MISSING + OPENED + UPLOADED + clean())
            (root / "parent-receipts.jsonl").write_text("".join(json.dumps(row) + "\n" for row in receipts()))
            (root / "host-io.diag").write_text(DIAG)
            (root / "opening.stdout").write_text(SUMMARY)
            for suffix, outputs in (("pass", [b"1-2 uart-1: AA\n", b"3-4 uart-1: BB\n"]),
                                    ("mismatch", [b"1-2 uart-1: CC\n"]),
                                    ("warning", [b"1-2 uart-1: frame warning\n"])):
                derived = root / suffix
                derived.mkdir()
                with patch.object(verification.subprocess, "run", side_effect=[SimpleNamespace(stdout=value, stderr=b"") for value in outputs]) as decode:
                    if suffix == "pass":
                        result = verification.verify_pair(root, Path("/synthetic/repo"), derived, analysis())
                        self.assertEqual(result["retained_host_read_bytes"], 1)
                        self.assertEqual(result["accepted_host_write_bytes"], 1)
                        self.assertEqual(result["source"]["raw_concerns"], analysis()["concerns"])
                        for call in decode.call_args_list:
                            command = call.args[0]
                            self.assertIn("--dont-scan", command)
                            self.assertIn("-i", command)
                            self.assertNotIn("--driver", command)
                    else:
                        with self.assertRaises(ValueError):
                            verification.verify_pair(root, Path("/synthetic/repo"), derived, analysis())

    def test_wrapper_without_approval_or_with_reused_output_never_runs(self):
        repo = Path(__file__).resolve().parents[3]
        with patch.object(wrapper, "run") as run, patch.object(wrapper.subprocess, "run") as process:
            with self.assertRaisesRegex(ValueError, "approval"):
                wrapper.check_once(repo / "target/cansim/unused", repo)
            with self.assertRaisesRegex(ValueError, "new child"):
                wrapper.check_once(repo, repo, approved=True)
            run.assert_not_called()
            process.assert_not_called()


class WrapperCompositionTests(unittest.TestCase):
    def test_wrapper_consumes_actual_verifier_and_saves_manifest_without_overwrite(self):
        repo = Path(__file__).resolve().parents[3]
        # Fake only physical run, saved waveform analysis and external decode.
        # Actual wrapper, supervisor receipt checks and pair verifier compose.
        with tempfile.TemporaryDirectory(prefix="cansim-wrapper-offline-") as name:
            root = Path(name) / "attempt"

            def fake_run(output, _repo):
                (output / "analyser.log").write_text(MISSING + OPENED + UPLOADED + clean())
                (output / "parent-receipts.jsonl").write_text("".join(json.dumps(row) + "\n" for row in receipts()))
                (output / "host-io.diag").write_text(DIAG)
                (output / "opening.stdout").write_text(SUMMARY)

            def fake_process(command, **kwargs):
                if command[0] == "git":
                    return SimpleNamespace(stdout="synthetic-head\n" if "rev-parse" in command else "")
                lane = next(item for item in command if item.startswith("uart:rx="))
                return SimpleNamespace(stdout=b"1-2 uart-1: AA\n" if "TX0" in lane else b"3-4 uart-1: BB\n", stderr=b"")

            with patch.object(wrapper.Path, "is_relative_to", return_value=True), \
                 patch.object(wrapper, "source_manifest", return_value={"hil/host/analyser_readiness.py": "synthetic-source-hash"}), \
                 patch.object(wrapper, "run", side_effect=fake_run) as run, \
                 patch.object(wrapper, "analyse_saved", return_value=analysis()), \
                 patch.object(wrapper.subprocess, "run", side_effect=fake_process):
                result = wrapper.check_once(root, repo, approved=True)
                self.assertEqual(result["frames"], 60)
                manifest = json.loads((root / "invocation-manifest.json").read_text())
                self.assertIn("hil/host/analyser_readiness.py", manifest["source_sha256"])
                self.assertEqual(json.loads((root / "verification.json").read_text())["source"]["raw_concerns"], analysis()["concerns"])
                with self.assertRaises(FileExistsError):
                    wrapper.check_once(root, repo, approved=True)
                self.assertEqual(run.call_count, 1)

    def test_saved_analyser_metadata_guards_survive_optimized_parent_environment(self):
        # Saved analysis relies on assertions for sample-rate/unit/lane checks.
        # A synthetic script at that exact boundary must still fail when the
        # parent environment requests -O; this uses Python only, no sigrok.
        source = "from pathlib import Path\nroot = Path(__file__).resolve().parent\nassert False, 'metadata guard active'\nprint('{}')\n"
        original_read_text = Path.read_text
        original_read_bytes = Path.read_bytes
        saved = Path("/synthetic/repo") / wrapper.ANALYSER

        def read_text(path, *args, **kwargs):
            return source if path == saved else original_read_text(path, *args, **kwargs)

        def read_bytes(path, *args, **kwargs):
            return source.encode() if path == saved else original_read_bytes(path, *args, **kwargs)

        with tempfile.TemporaryDirectory(prefix="cansim-metadata-guard-") as name, \
             patch.dict(os.environ, {"PYTHONOPTIMIZE": "1"}), \
             patch.object(Path, "read_text", new=read_text), \
             patch.object(Path, "read_bytes", new=read_bytes), \
             patch.object(wrapper, "ANALYSER_SHA256", hashlib.sha256(source.encode()).hexdigest()):
            with self.assertRaises(subprocess.CalledProcessError):
                wrapper.analyse_saved(Path(name), Path("/synthetic/repo"))
            self.assertIn("metadata guard active", (Path(name) / "analysis.stderr").read_text())

    def test_changed_saved_analyser_refuses_before_opening_or_subprocess(self):
        repo = Path(__file__).resolve().parents[3]
        original_read = Path.read_bytes

        def read_bytes(path):
            return b"changed saved analyser" if path == repo / wrapper.ANALYSER else original_read(path)

        with patch.object(Path, "read_bytes", new=read_bytes), \
             patch.object(wrapper, "run") as run, patch.object(wrapper.subprocess, "run") as process:
            with self.assertRaisesRegex(ValueError, "identity changed"):
                wrapper.check_once(repo / "target/cansim/unused", repo, approved=True)
            run.assert_not_called()
            process.assert_not_called()


if __name__ == "__main__":
    unittest.main()
