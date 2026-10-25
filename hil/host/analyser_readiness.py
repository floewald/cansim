"""Pure log-readiness decision for the bounded FX2 check; never opens hardware."""

from dataclasses import dataclass
import math
import re


@dataclass(frozen=True)
class Readiness:
    state: str
    reason: str
    clean_receipts: int = 0


def assess(log: str, elapsed: float, capture_exited: bool = False) -> Readiness:
    """Conservatively classify a complete current-run log snapshot, not liveness.

    Keep the original two-to-five-second host window. Log/sample clocks are not
    aligned by this decision, and accumulated receipts are not freshness proof.
    """
    if not math.isfinite(elapsed) or elapsed < 0 or elapsed > 5:
        return Readiness("refuse", "opening deadline or clock invalid")
    if capture_exited:
        return Readiness("refuse", "capture exited before opening")
    result = assess_source(log)
    if result.state == "ready" and elapsed < 2:
        return Readiness("wait", "await opening window", result.clean_receipts)
    return result


def assess_source(log: str) -> Readiness:
    """Assess retained source receipts without pretending a final log is live.

    Used by offline final verification as well as the opening-window decision.
    A successful final assessment says nothing about when the helper opened.
    """
    if len(log) > 8 * 1024 * 1024:
        return Readiness("refuse", "readiness log bound exceeded")
    receipts = 0
    logic = False
    pending_firmware = opened_firmware = False
    prefix = r"sr: \[[0-9:.]+\] "
    for line in log.splitlines(keepends=True):
        # A concurrent writer may be halfway through a failure line. Do not
        # admit an opening using the earlier healthy prefix in that snapshot.
        if not line.endswith("\n"):
            return Readiness("wait", "incomplete log line", receipts)
        line = line.rstrip("\r\n")
        missing = re.fullmatch(prefix + r"resource: Attempt to open '[^']*[/\\]fx2lafw-saleae-logic\.fw' failed: No such file or directory", line)
        if missing and receipts == 0:
            pending_firmware, opened_firmware = True, False
            continue
        if pending_firmware:
            if re.fullmatch(prefix + r"resource: Opened '[^']*[/\\]fx2lafw-saleae-logic\.fw'\.", line):
                opened_firmware = True
            elif opened_firmware and re.fullmatch(prefix + r"ezusb: Firmware upload done\.", line):
                pending_firmware = False
        if any(term in line.lower() for term in ("error", "overflow", "failed", "only sent")):
            return Readiness("refuse", "source fault", receipts)
        if "receive_transfer(): status" in line:
            status = re.search(r"receive_transfer\(\): status (.+?) received (\d+) bytes\.$", line)
            if status is None or status[1] != "LIBUSB_SUCCESS / LIBUSB_TRANSFER_COMPLETED" or int(status[2]) == 0:
                return Readiness("refuse", "invalid transfer receipt", receipts)
            receipts += 1
        logic = logic or "Received SR_DF_LOGIC" in line
    if pending_firmware:
        return Readiness("wait", "unresolved firmware search", receipts)
    if receipts >= 10 and logic:
        return Readiness("ready", "bounded source receipts", receipts)
    return Readiness("wait", "await source receipts", receipts)
