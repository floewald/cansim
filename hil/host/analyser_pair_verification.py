"""Offline verification for the normal-image pair; never selects a device."""

from dataclasses import asdict
import json
from pathlib import Path
import re
import subprocess

from analyser_readiness import assess_source


def require(condition, reason):
    # Unlike assert, acceptance checks must also run under python -O.
    if not condition:
        raise ValueError(reason)


def verify_source(analysis, log):
    source = assess_source(log)
    require(source.state == "ready", "final source refused: " + source.reason)
    require(analysis["complete"] is True and analysis["samples"] == 50_000_000
            and analysis["expectedSamples"] == 50_000_000
            and analysis["rateHzNominal"] == 2_000_000, "incomplete/wrong acquisition")
    require(not analysis["nonCompletedTransfers"] and analysis["zeroLengthTransfers"] == 0,
            "bad transfer outcome")
    require(analysis["transferReceipts"] == source.clean_receipts, "transfer count mismatch")
    # Preserve broad legacy concerns as evidence, alongside their typed meaning.
    # Never clear the old analyser's concern list just to pass an empty-list test.
    return {"raw_concerns": list(analysis["concerns"]),
            "source_classification": source.state, "source_assessment": asdict(source)}


def verify_supervisor(rows):
    for kind in ("capture_launch_enter", "capture_launch_return", "helper_launch_enter",
                 "helper_launch_return", "capture_wait_return", "helper_wait_return", "supervisor_finished"):
        matches = [row for row in rows if row["kind"] == kind]
        require(len(matches) == 1, "missing/duplicate supervisor receipt: " + kind)
        if kind.endswith("wait_return"):
            require(matches[0]["returncode"] == 0, "child did not finish successfully")
    require(rows[-1]["kind"] == "supervisor_finished" and rows[-1]["opening_attempted"] is True,
            "no completed opening")
    allowed = {"capture_launch_enter", "capture_launch_return", "helper_launch_enter",
               "helper_launch_return", "capture_wait_return", "helper_wait_return", "supervisor_finished"}
    require(all(row["kind"] in allowed for row in rows), "refusal/deadline/unrecognised supervisor receipt")


def host_bytes(diagnostic):
    require(diagnostic.count("adapter-original-io:\n") == 1, "missing/duplicate original I/O section")
    section = diagnostic.split("adapter-original-io:\n", 1)[1]
    require("truncation=None\n" in section and section.endswith("export=finished\n"),
            "unfinished/truncated diagnostics")
    reads, writes = [], []
    for line in section.splitlines():
        match = re.fullmatch(r"(\d+) (\d+) (\d+) (read|write|flush) ok:(\d+) ([0-9a-f]+|-)", line)
        if match:
            data = b"" if match[6] == "-" else bytes.fromhex(match[6])
            require(len(data) == int(match[5]), "I/O byte length mismatch")
            if match[4] == "read":
                reads.append(data)
            elif match[4] == "write":
                writes.append(data)
        elif re.match(r"\d+ ", line):
            # Normal bounded reads may time out. Never ignore failed writes or
            # unknown numeric event lines when comparing host evidence to wire.
            require(re.fullmatch(r"\d+ \d+ \d+ read error:TimedOut:None -", line) is not None,
                    "unverified original I/O outcome")
    require(reads and writes, "missing original read/write bytes")
    return b"".join(reads), writes


def verify_summary(stdout):
    summaries = re.findall(r"^Result: state=(\w+), frames=(\d+), Stop confirmed=(\w+), fault=(.*), omitted records/bytes=(\d+)/(\d+)$", stdout, re.M)
    require(len(summaries) == 1, "missing/duplicate helper result")
    state, frames, stop, fault, records, byte_count = summaries[0]
    require(state == "Stopped" and int(frames) > 0 and stop == "true" and fault == "None"
            and records == "0" and byte_count == "0", "helper/Stop/omission fault")
    requests = re.findall(r"^-> (\w+) request=(\d+) LocallyAccepted$", stdout, re.M)
    require(requests == [("Discover", "1"), ("Start", "99"), ("Stop", "100")]
            and len(re.findall(r"^->", stdout, re.M)) == 3, "unexpected requests/retry/control")
    return int(frames)


def verify_pair(root: Path, repo: Path, derived: Path, analysis):
    """Read originals; create only new derived decoder artifacts in derived."""
    verify_supervisor([json.loads(line) for line in (root / "parent-receipts.jsonl").read_text().splitlines()])
    source = verify_source(analysis, (root / "analyser.log").read_text())
    reads, writes = host_bytes((root / "host-io.diag").read_text())
    frames = verify_summary((root / "opening.stdout").read_text())
    result = dict(complete_acquisition=True, retained_host_read_bytes=len(reads),
                  accepted_host_write_bytes=sum(map(len, writes)), accepted_host_write_calls=len(writes),
                  source=source, uart={}, frames=frames, stop_confirmed=True,
                  request_types=["Discover", "Start", "Stop"],
                  non_claim="Bounded normal-image pair only; not watchdog root cause, long-run acceptance, physical clock alignment or servo proof.")
    for label, lane, expected in (("tx0", "TX0 / GPIO1", reads), ("rx0", "RX0 / GPIO3", b"".join(writes))):
        command = [str(repo / "target/cansim/sigrok-prefix/bin/sigrok-cli"), "--dont-scan",
                   "-i", str(root / "waveform.sr"), "-P",
                   f"uart:rx={lane}:baudrate=115200:data_bits=8:parity=none:stop_bits=1",
                   "-A", "uart=rx-data:rx-warning", "--protocol-decoder-samplenum"]
        observed = subprocess.run(command, check=True, capture_output=True, timeout=45)
        with (derived / f"{label}-annotations.txt").open("xb") as output:
            output.write(observed.stdout)
        with (derived / f"{label}-decoder.stderr").open("xb") as output:
            output.write(observed.stderr)
        values = []
        for line in observed.stdout.decode().splitlines():
            match = re.fullmatch(r"(\d+)-(\d+) uart-1: ([0-9A-Fa-f]{2})", line)
            require(match is not None, "UART warning/unrecognised decoder output")
            require(0 <= int(match[1]) <= int(match[2]) < analysis["samples"], "decoder range outside capture")
            values.append((int(match[1]), int(match[2]), int(match[3], 16)))
        require(not observed.stderr and bytes(value[2] for value in values) == expected,
                "UART stderr or host/wire byte mismatch: " + label)
        result["uart"][label] = dict(decoded_bytes=len(values), equals_retained_host_bytes=True,
                                    first_data_s_nominal=values[0][0] / 2e6 if values else None,
                                    last_data_s_nominal=values[-1][1] / 2e6 if values else None)
    return result
