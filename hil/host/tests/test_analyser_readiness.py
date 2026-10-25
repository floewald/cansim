"""Synthetic log tests only; no serial device, scan, capture or saved raw bytes."""

from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from analyser_readiness import assess


def clean(count=10):
    return "".join(
        "sr: [00:02.1] fx2lafw: receive_transfer(): status "
        "LIBUSB_SUCCESS / LIBUSB_TRANSFER_COMPLETED received 20480 bytes.\n"
        "cli: Received SR_DF_LOGIC (20480 bytes, unitsize = 1).\n"
        for _ in range(count))


MISSING = ("sr: [00:00.1] resource: Attempt to open "
           "'/synthetic/user/fx2lafw-saleae-logic.fw' failed: No such file or directory\n")
OPENED = ("sr: [00:00.2] resource: Opened "
          "'/synthetic/prefix/fx2lafw-saleae-logic.fw'.\n")
UPLOADED = "sr: [00:00.3] ezusb: Firmware upload done.\n"


class ReadinessTests(unittest.TestCase):
    def test_successful_firmware_search_fallback_can_become_ready(self):
        self.assertEqual(assess(MISSING + OPENED + UPLOADED + clean(), 2.5).state, "ready")

    def test_unresolved_fallback_waits_but_cannot_qualify(self):
        for log in (MISSING, MISSING + OPENED, MISSING + clean(),
                    MISSING + UPLOADED + clean(),
                    MISSING + OPENED.replace("saleae-logic", "other") + UPLOADED + clean()):
            with self.subTest(log=log):
                self.assertEqual(assess(log, 2.5).state, "wait")
                self.assertEqual(assess(log, 5.001).state, "refuse")

    def test_genuine_failure_is_not_cleared_by_later_healthy_data(self):
        for fault in ("sr: error: broken source\n", "sr: fx2lafw: acquisition failed\n",
                      "sr: fx2lafw: overflow\n", "sr: fx2lafw: only sent 8 bytes\n",
                      MISSING.replace("No such file or directory", "Permission denied")):
            with self.subTest(fault=fault):
                self.assertEqual(assess(fault + OPENED + UPLOADED + clean(), 2.5).state, "refuse")

    def test_bad_or_zero_transfer_always_refuses(self):
        for status in ("LIBUSB_ERROR_IO / LIBUSB_TRANSFER_ERROR", "LIBUSB_SUCCESS / LIBUSB_TRANSFER_CANCELLED"):
            self.assertEqual(assess(clean().replace("LIBUSB_SUCCESS / LIBUSB_TRANSFER_COMPLETED", status, 1), 2.5).state, "refuse")
        self.assertEqual(assess(clean().replace("received 20480 bytes", "received 0 bytes", 1), 2.5).state, "refuse")

    def test_readiness_boundaries_still_apply(self):
        self.assertEqual(assess(clean(), 1.99).state, "wait")
        self.assertEqual(assess(clean(9), 2.5).state, "wait")
        self.assertEqual(assess(clean().replace("Received SR_DF_LOGIC", "no logic"), 2.5).state, "wait")
        self.assertEqual(assess(clean(), 5).state, "ready")
        for elapsed in (5.001, float("nan"), float("inf"), -1):
            self.assertEqual(assess(clean(), elapsed).state, "refuse")
        self.assertEqual(assess(clean(), 2.5, capture_exited=True).state, "refuse")

    def test_partial_or_malformed_transfer_cannot_qualify(self):
        self.assertEqual(assess(clean() + "sr: receive_transfer(): status LIBUSB_ERROR", 2.5).state, "wait")
        self.assertEqual(assess(clean() + "sr: receive_transfer(): status nonsense\n", 2.5).state, "refuse")

    def test_search_failure_after_data_is_not_startup_fallback(self):
        self.assertEqual(assess(clean() + MISSING + OPENED + UPLOADED, 2.5).state, "refuse")


if __name__ == "__main__":
    unittest.main()
