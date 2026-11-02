"""Packaging checks use synthetic PE headers; execution is a Windows job gate."""

import json
import struct
import tempfile
import unittest
from pathlib import Path

from assemble import check_windows_executable, write_workspace


class PackageContract(unittest.TestCase):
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
            self.assertEqual(generate["args"][0], "-3.11")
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
