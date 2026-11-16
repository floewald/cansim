"""Focused false-success and subprocess checks for pilot readiness."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import pilot_check as check


class PilotCheckTest(unittest.TestCase):
    def test_reply_parser_rejects_bad_json_duplicate_wrong_id_and_error(self):
        for raw in (b'bad\n', b'{"jsonrpc":"2.0","id":1,"result":{}}\n' * 2,
                    b'{"jsonrpc":"2.0","id":2,"result":{}}\n',
                    b'{"jsonrpc":"2.0","id":1,"error":{"code":-1}}\n'):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                check.parse_replies(raw, [1])

    def test_denial_cannot_be_replaced_with_success_or_unrelated_error(self):
        check.check_denial({"error":{"code":-32602,"message":"tool unavailable under this launch policy"}})
        for reply in ({"result":{}}, {"error":{"code":-32600,"message":"other"}},
                      {"error":{"code":-32602,"message":"bad args"}}):
            with self.assertRaises(ValueError): check.check_denial(reply)

    def test_mixed_fd_false_success_is_rejected(self):
        with self.assertRaises(ValueError): check.check_mixed_fd({"running":False,"observations":[]})

    def test_missing_binaries_refuse(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaisesRegex(ValueError, "missing"):
                check.binary_paths(Path(d))

    def test_process_timeout_and_output_limit(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaisesRegex(ValueError, "timed out"):
                check.run_process([sys.executable, "-c", "import time; time.sleep(2)"], Path(d), timeout=0.1)
            with self.assertRaisesRegex(ValueError, "output limit"):
                check.run_process([sys.executable, "-c", "print('x'*200000)"], Path(d), limit=4096)

    @unittest.skipUnless(os.name == "posix", "POSIX process groups required")
    def test_exited_parent_with_inherited_pipe_does_not_escape_deadline(self):
        import time
        with tempfile.TemporaryDirectory() as d:
            started = time.monotonic()
            with self.assertRaisesRegex(ValueError, "timed out"):
                check.run_process([sys.executable, "-c", "import subprocess,sys; subprocess.Popen([sys.executable,'-c','import time; time.sleep(2)'])"], Path(d), timeout=0.2)
            self.assertLess(time.monotonic() - started, 1.5)

    def test_unsupported_platform_refuses_before_launch(self):
        with patch.object(check.sys, "platform", "win32"), patch.object(check.subprocess, "Popen") as launch:
            with self.assertRaisesRegex(ValueError, "macOS and Linux"):
                check.run_process(["ignored"], Path("."))
            launch.assert_not_called()

    def test_nonzero_or_malformed_subprocess_fails(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaisesRegex(ValueError, "exited"):
                check.run_process([sys.executable, "-c", "raise SystemExit(3)"], Path(d))
            raw = check.run_process([sys.executable, "-c", "print('bad')"], Path(d))
            with self.assertRaises(ValueError): check.parse_replies(raw, [1])


if __name__ == "__main__":
    unittest.main()
