"""Real pinned XL structures, fake driver I/O; never construct a VectorBus."""

import io
import json
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import Mock, patch

from can.interfaces.vector import canlib, xldefine
from can.interfaces.vector.exceptions import VectorError
from cansim_vector import cli, vector


class DiscoveryTests(unittest.TestCase):
    def command(self, name, driver):
        err, out = io.StringIO(), io.StringIO()
        with (
            patch.object(vector, "_load_canlib", return_value=canlib),
            patch.object(canlib, "xldriver", driver),
            patch.object(canlib, "VectorBus") as bus,
            redirect_stderr(err),
            redirect_stdout(out),
        ):
            status = cli.main([name])
        bus.assert_not_called()
        return status, json.loads(out.getvalue() or err.getvalue())

    def driver(self, count=0, supported=True):
        driver = Mock(spec=["xlOpenDriver", "xlGetDriverConfig", "xlCloseDriver"])

        def populate(config):
            config.channelCount = count
            for i in range(count):
                channel = config.channel[i]
                channel.name = b"private-device-name"
                channel.serialNumber = 998877
                channel.hwChannel = i
                channel.channelIndex = i + 1
                channel.hwType = (
                    xldefine.XL_HardwareType.XL_HWTYPE_VN1640 if supported else 0
                )
                channel.channelBusCapabilities = (
                    xldefine.XL_BusCapabilities.XL_BUS_ACTIVE_CAP_CAN
                )

        driver.xlGetDriverConfig.side_effect = populate
        return driver

    def test_missing_runtime_is_failure_not_empty_success(self):
        status, report = self.command("devices", None)
        self.assertEqual(status, 1)
        self.assertEqual(report["code"], "vector_runtime_unavailable")
        self.assertEqual(report["discovery"], "not_attempted")
        self.assertNotIn("devices", report)

    def test_actual_vendor_helper_swallows_error_but_our_cli_does_not(self):
        driver = self.driver()
        driver.xlGetDriverConfig.side_effect = VectorError(
            1, "private-driver-canary", "private-function"
        )
        with patch.object(canlib, "xldriver", driver):
            self.assertEqual(canlib.get_channel_configs(), [])
        driver.reset_mock()
        status, report = self.command("devices", driver)
        self.assertEqual(status, 1)
        self.assertEqual(report["code"], "vector_discovery_failed")
        self.assertEqual(report["runtime"], "available")
        self.assertNotIn("private-", json.dumps(report))
        driver.xlCloseDriver.assert_called_once()

    def test_zero_channels_is_a_successful_discovery(self):
        driver = self.driver()
        status, report = self.command("devices", driver)
        self.assertEqual(status, 0)
        self.assertEqual(report["devices"], [])
        self.assertEqual(report["discovery"], "no_channels")
        self.assertEqual(
            [call[0] for call in driver.mock_calls],
            ["xlOpenDriver", "xlGetDriverConfig", "xlCloseDriver"],
        )

    def test_local_devices_and_shareable_doctor_separate_identity(self):
        status, local = self.command("devices", self.driver(2))
        self.assertEqual(status, 0)
        self.assertEqual(local["devices"][0]["serial"], 998877)
        status, report = self.command("doctor", self.driver(2))
        self.assertEqual(status, 0)
        self.assertEqual(report["supported_family"], "present")
        self.assertEqual(report["supported_can_channels"], 2)
        self.assertEqual(report["physical_readiness"], "not_checked")
        self.assertNotIn("private-", json.dumps(report))
        self.assertNotIn("998877", json.dumps(report))
        self.assertNotIn("devices", report)
        status, other = self.command("doctor", self.driver(1, supported=False))
        self.assertEqual(status, 0)
        self.assertEqual(other["discovery"], "channels_found")
        self.assertEqual(other["supported_family"], "absent")

    def test_open_and_cleanup_failures_are_never_success(self):
        for method in ("xlOpenDriver", "xlCloseDriver"):
            with self.subTest(method=method):
                driver = self.driver()
                getattr(driver, method).side_effect = OSError("private-driver-canary")
                status, report = self.command("doctor", driver)
                self.assertEqual(status, 1)
                self.assertEqual(report["code"], "vector_discovery_failed")
                self.assertNotIn("private-driver-canary", json.dumps(report))
                if method == "xlOpenDriver":
                    driver.xlGetDriverConfig.assert_not_called()
                    driver.xlCloseDriver.assert_not_called()


if __name__ == "__main__":
    unittest.main()
