"""Packaging checks use synthetic PE headers; execution is a Windows job gate."""

import json
import struct
import subprocess
import tempfile
import unittest
from pathlib import Path

from assemble import ROOT, check_windows_executable, write_workspace


class PackageContract(unittest.TestCase):
    def test_git_windows_checkout_preserves_exact_arxml_bytes(self):
        # Exercise Git's real conversion, not just an attribute-text assertion.
        with tempfile.TemporaryDirectory() as root:
            out = Path(root)
            subprocess.run(["git", "init", "--quiet", root], check=True)
            attrs = ROOT / ".gitattributes"
            if attrs.exists():
                (out / ".gitattributes").write_bytes(attrs.read_bytes())
            fixtures = {
                "lf.arxml": b"<AUTOSAR>\n</AUTOSAR>\n",
                "crlf.arxml": b"<AUTOSAR>\r\n</AUTOSAR>\r\n",
                "ordinary.txt": b"ordinary\ntext\n",
            }
            for name, content in fixtures.items():
                (out / name).write_bytes(content)
            subprocess.run(
                ["git", "-c", "core.autocrlf=false", "add", "."], cwd=out, check=True
            )
            for name, content in fixtures.items():
                result = subprocess.check_output(
                    [
                        "git",
                        "-c",
                        "core.autocrlf=true",
                        "cat-file",
                        "--filters",
                        f":{name}",
                    ],
                    cwd=out,
                )
                expected = (
                    content
                    if name.endswith(".arxml")
                    else content.replace(b"\n", b"\r\n")
                )
                self.assertEqual(result, expected, name)

    def test_refuse_macos_or_wrong_architecture(self):
        with tempfile.TemporaryDirectory() as root:
            path = Path(root) / "Cansim.exe"
            path.write_bytes(b"\xcf\xfa\xed\xfe" + bytes(128))
            with self.assertRaises(ValueError):
                check_windows_executable(path)
            pe = bytearray(128)
            pe[:2] = b"MZ"
            struct.pack_into("<I", pe, 0x3C, 64)
            pe[64:68] = b"PE\0\0"
            struct.pack_into("<H", pe, 68, 0x8664)
            path.write_bytes(pe)
            check_windows_executable(path)
            struct.pack_into("<H", pe, 68, 0xAA64)
            path.write_bytes(pe)
            with self.assertRaises(ValueError):
                check_windows_executable(path)

    def test_workspace_uses_same_binaries_and_explicit_authoring(self):
        with tempfile.TemporaryDirectory(prefix="Cansim with spaces ") as root:
            out = Path(root)
            write_workspace(out)
            workspace = json.loads((out / "Cansim.code-workspace").read_text())
            self.assertEqual(workspace["folders"], [{"path": "."}])
            tasks = workspace["tasks"]["tasks"]
            self.assertTrue(all(t["type"] == "process" for t in tasks))
            self.assertEqual(tasks[0]["command"], "${workspaceFolder}/Cansim.exe")
            generate = next(t for t in tasks if "Generate" in t["label"])
            self.assertEqual(generate["command"], "${input:pythonExecutable}")
            self.assertTrue(generate["args"][0].endswith("generate.py"))
            validate = next(t for t in tasks if "Validate" in t["label"])
            self.assertEqual(validate["command"], "${workspaceFolder}/cansim-cli.exe")
            self.assertEqual(validate["args"][-1], generate["args"][-1])
            self.assertFalse(
                (out / ".vscode/mcp.json").exists(),
                "no invented grant or independent session",
            )
            self.assertIn(".vscode/mcp.json", (out / ".gitignore").read_text())


if __name__ == "__main__":
    unittest.main()
