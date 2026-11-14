"""Exercise the software-only command through its public shell entry point."""
import json
from pathlib import Path
import subprocess
import unittest

COMMAND = Path(__file__).with_name("rehearse.sh")


class RehearsalTests(unittest.TestCase):
    def run_case(self, gateway, ecu, value="677"):
        result = subprocess.run([COMMAND, gateway, ecu, value], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def test_one_confirmed_round_trip(self):
        result = self.run_case("exchange", "exchange")
        self.assertEqual(result["exchange"], "reply_matched")
        self.assertEqual([f["id"] for f in result["frames"]], [0x510, 0x511])
        for message, opcode in zip(result["frames"], (1, 2)):
            self.assertEqual(message["data_hex"], f"01{opcode:02x}01000000a50200000000")
            self.assertEqual((message["length"], message["fd"], message["brs"]), (12, True, True))

    def test_missing_responder_and_listening_gateway(self):
        self.assertEqual(self.run_case("exchange", "absent")["exchange"], "no_reply")
        listening_ecu = self.run_case("exchange", "listen")
        self.assertEqual(len(listening_ecu["frames"]), 1)
        self.assertEqual(listening_ecu["exchange"], "no_reply")
        for gateway in ("inactive", "listen"):
            report = self.run_case(gateway, "exchange")
            self.assertEqual((report["frames"], report["exchange"]), ([], "no_request"))

    def test_invalid_value_is_not_truncated(self):
        for value in ("65536", "-1", "1.2"):
            result = subprocess.run([COMMAND, "exchange", "exchange", value], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse(result.stdout)


if __name__ == "__main__":
    unittest.main()
