"""Prepared one-shot normal-image supervisor; importing it performs no I/O.

This is a versioned replacement for the saved local runner, not permission to
run hardware. No default CLI entry point: a fresh approved wrapper must provide
an unused evidence directory and call run once after the operator preflight.
"""

import hashlib
import json
from pathlib import Path
import subprocess
import time

from analyser_readiness import assess


def run(root: Path, repo: Path):
    tool = repo / "target/cansim/sigrok-prefix/bin/sigrok-cli"
    helper_path = repo / "target/cansim/handshake-progress-20261024-63hFUH/target/debug/guarded-observer-progress"
    # Create-new receipts also prohibit rerunning into an existing attempt.
    with (root / "parent-receipts.jsonl").open("x") as journal:
        def event(kind, **fields):
            row = dict(host_monotonic_ns=time.monotonic_ns(), kind=kind, **fields)
            journal.write(json.dumps(row) + "\n")
            journal.flush()
            print(json.dumps(row), flush=True)

        for path, expected in (
            (tool, "c91957a78a69abbb2bdb800dec25f96397315b37079eeaff2514e4dc29a72aaf"),
            (helper_path, "20b18fc2472c080a22477e3ed78e94c216e89379c0ad24e0f7ef9f9156fed55a"),
        ):
            if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
                raise RuntimeError("prepared executable identity changed")
        owner = subprocess.run(["lsof", "-nP", "/dev/cu.usbserial-0001", "/dev/cu.usbserial-6"],
                               capture_output=True, text=True, timeout=3)
        if owner.returncode != 1 or owner.stdout or owner.stderr:
            raise RuntimeError("ownership absent/ambiguous preflight refused")
        with (root / "capture.stdout").open("xb") as out, (root / "analyser.log").open("xb") as log, \
             (root / "opening.stdout").open("xb") as hout, (root / "opening.stderr").open("xb") as herr:
            command = [str(tool), "--dont-scan", "--driver", "fx2lafw:conn=1.4",
                       "--config", "samplerate=2m", "--samples", "50000000", "--channels",
                       "D0=TX0 / GPIO1,D1=RX0 / GPIO3,D2=Gateway D21 / CTX,D3=Gateway D22 / CRX,D4=Gateway D25,D5=Gateway EN,D6=Gateway GPIO26,D7=Gateway GPIO0",
                       "--output-file", str(root / "waveform.sr"), "--loglevel", "5"]
            event("capture_launch_enter", command=command)
            started = time.monotonic()
            capture = subprocess.Popen(command, stdout=out, stderr=log)
            event("capture_launch_return", pid=capture.pid)
            helper = None
            helper_started = None
            refused = capture_done = helper_done = False
            while True:
                now = time.monotonic()
                elapsed = now - started
                if helper is None and not refused and elapsed >= 2:
                    # Bounded snapshot; preserve originals, never rewrite benign
                    # search failures out of the log to manufacture clean evidence.
                    with (root / "analyser.log").open(encoding="utf-8", errors="strict") as source:
                        text = source.read(8 * 1024 * 1024 + 1)
                    decision = assess(text, elapsed, capture.poll() is not None)
                    if decision.state == "refuse":
                        event("opening_refused", reason=decision.reason, elapsed_host_seconds=elapsed)
                        refused = True
                    elif decision.state == "ready":
                        command = [str(helper_path), "--port", "/dev/cu.usbserial-0001",
                                   "--isolated-bench", "--servo-disconnected", "--seconds", "5",
                                   "--diagnostics", str(root / "host-io.diag")]
                        # Parsing must not extend the unchanged opening window.
                        if time.monotonic() - started > 5 or capture.poll() is not None:
                            event("opening_refused", reason="early launch deadline expired or capture exited")
                            refused = True
                        else:
                            event("helper_launch_enter", command=command, clean_receipts=decision.clean_receipts)
                            helper_started = time.monotonic()
                            helper = subprocess.Popen(command, stdout=hout, stderr=herr)
                            event("helper_launch_return", pid=helper.pid)
                if not capture_done and capture.poll() is not None:
                    event("capture_wait_return", returncode=capture.wait())
                    capture_done = True
                if not capture_done and elapsed >= 35:
                    event("capture_deadline_terminate_owned_child")
                    capture.terminate()
                    try:
                        capture.wait(timeout=1)
                    except subprocess.TimeoutExpired:
                        capture.kill()
                        capture.wait(timeout=1)
                    event("capture_wait_return", returncode=capture.returncode)
                    capture_done = True
                if helper is not None and not helper_done:
                    if helper.poll() is not None:
                        event("helper_wait_return", returncode=helper.wait())
                        helper_done = True
                    elif now - helper_started >= 45:
                        event("helper_deadline_ownership_uncertain_NOT_KILLED", pid=helper.pid)
                        return
                if capture_done and (helper_done or helper is None):
                    event("supervisor_finished", opening_attempted=helper is not None)
                    return
                time.sleep(.05)
