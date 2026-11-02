"""Installation policy; Windows process coverage also exercises the CMD entry."""

import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location(
    "setup_windows", ROOT / "setup_windows.py"
)
setup = importlib.util.module_from_spec(spec)
spec.loader.exec_module(setup)


class SetupTests(unittest.TestCase):
    def test_wrong_version_bitness_or_implementation_never_creates_environment(self):
        for version, bits, impl in (
            ((3, 12), 64, "CPython"),
            ((3, 11), 32, "CPython"),
            ((3, 11), 64, "PyPy"),
        ):
            with (
                self.subTest(version=version, bits=bits, impl=impl),
                tempfile.TemporaryDirectory() as folder,
            ):
                root = Path(folder)
                (root / "python-version.txt").write_text("3.11\n")
                with (
                    patch.object(setup.sys, "version_info", version),
                    patch.object(setup.struct, "calcsize", return_value=bits // 8),
                    patch.object(
                        setup.platform, "python_implementation", return_value=impl
                    ),
                    patch.object(setup.sys, "platform", "win32"),
                    patch.object(setup.subprocess, "run") as run,
                    self.assertRaisesRegex(ValueError, "CPython 3.11.*64-bit"),
                ):
                    setup.install(root)
                self.assertFalse((root / ".venv").exists())
                run.assert_not_called()

    def test_install_uses_selected_python_and_only_pinned_offline_wheels(self):
        with tempfile.TemporaryDirectory(prefix="setup with spaces ") as folder:
            root = Path(folder)
            (root / "python-version.txt").write_text("3.11\n")
            with (
                patch.object(setup, "check_interpreter"),
                patch.object(setup.subprocess, "run") as run,
            ):
                setup.install(root)
            commands = [c.args[0] for c in run.call_args_list]
            self.assertEqual(
                commands[0], [sys.executable, "-m", "venv", str(root / ".venv")]
            )
            self.assertEqual(commands[1][0], str(root / ".venv/Scripts/python.exe"))
            for option in (
                "--isolated",
                "--no-index",
                "--only-binary=:all:",
                "--no-cache-dir",
            ):
                self.assertIn(option, commands[1])
            self.assertEqual(
                commands[1][commands[1].index("-r") + 1],
                str(root / "requirements-lock.txt"),
            )

    def test_existing_environment_is_never_modified(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "python-version.txt").write_text("3.11\n")
            (root / ".venv").mkdir()
            sentinel = root / ".venv/user-owned.txt"
            sentinel.write_text("keep")
            with (
                patch.object(setup, "check_interpreter"),
                patch.object(setup.subprocess, "run") as run,
                self.assertRaisesRegex(ValueError, "already exists"),
            ):
                setup.install(root)
            self.assertEqual(sentinel.read_text(), "keep")
            run.assert_not_called()

    @unittest.skipUnless(sys.platform == "win32", "CMD execution requires Windows")
    def test_cmd_explicit_and_launcher_routes_and_missing_launcher(self):
        # A probe replaces only the installation body: execute the actual CMD
        # with paths containing spaces and a PATH with no real py launcher.
        with tempfile.TemporaryDirectory(prefix="Cansim setup ") as folder:
            root = Path(folder)
            shutil.copyfile(ROOT / "setup-windows.cmd", root / "setup-windows.cmd")
            (root / "python-version.txt").write_text("3.11\n")
            (root / "setup_windows.py").write_text(
                "import json, sys; print(json.dumps({'executable': sys.executable}))\n"
            )
            cmd = os.environ["COMSPEC"]
            env = {
                **os.environ,
                "PATH": str(Path(os.environ["SystemRoot"]) / "System32"),
            }

            def invoke(args):
                return subprocess.run(
                    [cmd, "/d", "/c", "setup-windows.cmd", *args],
                    cwd=root,
                    env=env,
                    text=True,
                    capture_output=True,
                    check=False,
                )

            explicit = invoke([sys.executable])
            self.assertEqual(explicit.returncode, 0, explicit.stdout + explicit.stderr)
            self.assertEqual(
                Path(json.loads(explicit.stdout)["executable"]), Path(sys.executable)
            )
            missing = invoke([])
            self.assertNotEqual(missing.returncode, 0)
            self.assertIn("python.exe", missing.stdout)
            # Controlled launcher simulates py's version selection; capture its
            # argument so the bundle cannot accidentally request a different ABI.
            (root / "py.cmd").write_text(
                '@echo off\nif not "%~1"=="-3.11" exit /b 99\n"'
                + sys.executable
                + '" "%~2"\nexit /b %errorlevel%\n'
            )
            env["PATH"] = str(root) + os.pathsep + env["PATH"]
            launcher = invoke([])
            self.assertEqual(launcher.returncode, 0, launcher.stdout + launcher.stderr)
            self.assertEqual(
                Path(json.loads(launcher.stdout)["executable"]), Path(sys.executable)
            )


if __name__ == "__main__":
    unittest.main()
