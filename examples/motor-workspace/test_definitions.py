"""Authoring contracts; run with python3 -m unittest discover in this folder."""
import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from definitions import MotorWorkspace, Panel, TargetAction, Signal, CyclicMessage, motor
from dataclasses import replace
from generate import generate


class PanelDefinitions(unittest.TestCase):
    def test_editor_hints_leave_servo_and_cyclic_output_byte_identical(self):
        # Golden SHA-256 values are from the two examples before editor hints.
        expected = {
            "servo": "f3ebfe27c98fad38d41bfe6ad6775a14317b155c3801dd2b826fdaaa4544f09b",
            "cyclic": "a982f741f711d9d4d319eb26270b16095a342583da8e472bfeb210e52db2b64f",
        }
        with tempfile.TemporaryDirectory() as directory:
            for name, digest in expected.items():
                output = Path(directory) / f"{name}.json"
                generate(Path(__file__).parent / name, output)
                self.assertEqual(hashlib.sha256(output.read_bytes()).hexdigest(), digest)
                with self.assertRaises(FileExistsError):
                    generate(Path(__file__).parent / name, output)
                self.assertEqual(hashlib.sha256(output.read_bytes()).hexdigest(), digest)

    def test_cyclic_entrypoints_and_type_identity_near_misses(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "cyclic.json"
            generate(Path(__file__).parent / "cyclic", output)
            document = json.loads(output.read_text())
            self.assertEqual(document["version"], 3)
            self.assertEqual(document["cyclic_command"]["period_ms"], 20)
            self.assertEqual(document["cyclic_command"]["signal"]["name"], "Target position")
            with self.assertRaises(FileExistsError):
                generate(Path(__file__).parent / "cyclic", output)
        low, high = TargetAction("low", 400), TargetAction("high", 600)
        panel = Panel("Inputs")
        panel.button("High", action=high)
        signal = Signal("Target")
        command = CyclicMessage("MotorCommand", signal, 20)
        invalid = [replace(command, period_ms=value) for value in (True, 0, 11, 1001)]
        invalid += [replace(command, can_id=True), replace(command, can_id=0x101),
                    replace(command, extended=True), replace(command, extended=0),
                    replace(command, frame_form="fd_data"), replace(command, dlc=8),
                    replace(command, signal="target")]
        invalid += [replace(command, signal=replace(signal, **{key: value})) for key, value in
                    [("start_bit", False), ("start_bit", 1), ("bit_length", 15),
                     ("byte_order", "big_endian"), ("minimum", 1), ("maximum", 1001)]]
        with tempfile.TemporaryDirectory() as directory:
            for index, message in enumerate(invalid):
                output = Path(directory) / f"bad-{index}.json"
                with self.assertRaises(ValueError):
                    MotorWorkspace("Bench", 100, (low, high), message).write(output, panel=panel)
                self.assertFalse(output.exists())
            with self.assertRaises(ValueError):
                MotorWorkspace("Bench", 100, (low, high), command).write(Path(directory) / "no-panel.json")

    def test_explicit_entrypoints_and_separate_namespaces(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "config").mkdir()
            (root / "panels").mkdir()
            (root / "config" / "workspace.py").write_text(
                'low = TargetAction("low", 400)\nhigh = TargetAction("high", 600)\n'
                'workspace = MotorWorkspace("Bench", 100, (low, high))\n'
            )
            panel_path = root / "panels" / "main.py"
            panel_path.write_text('assert "low" not in globals()\npanel = Panel("Controls")\npanel.button("Low", action=actions.low)\n')
            (root / "panels" / "ignored.py").write_text('raise RuntimeError("must not scan")\n')
            generate(root, root / "out.json")
            self.assertEqual(json.loads((root / "out.json").read_text())["panel"]["widgets"][0]["action_id"], "low")
            panel_path.write_text('panel = Panel("Controls")\npanel.button("Oops", action=actions.missing)\n')
            with self.assertRaisesRegex(ValueError, "no configured action"):
                generate(root, root / "bad.json")
            self.assertFalse((root / "bad.json").exists())

    def test_references_emit_inert_v2_and_preserve_v1(self):
        low, high = TargetAction("low", 400), TargetAction("high", 600)
        workspace = MotorWorkspace("Bench", 100, (low, high))
        panel = Panel("Controls")
        panel.button("Low", action=low)
        panel.value("Model position", source=motor.reported_actual_ticks)
        panel.indicator("Received", source=motor.status_available)
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "panel.json"
            workspace.write(path, panel=panel)
            generated = json.loads(path.read_text())
            self.assertEqual(generated["version"], 2)
            self.assertEqual(generated["panel"]["widgets"][0]["action_id"], "low")
            self.assertEqual(generated["panel"]["widgets"][1]["source"], "motor.reported_actual_ticks")
            with self.assertRaises(FileExistsError):
                workspace.write(path, panel=panel)
            workspace.write(Path(directory) / "old.json")
            self.assertEqual(json.loads((Path(directory) / "old.json").read_text())["version"], 1)

    def test_foreign_action_and_wrong_catalogue_type_never_create_output(self):
        low, high = TargetAction("low", 400), TargetAction("high", 600)
        workspace = MotorWorkspace("Bench", 100, (low, high))
        panel = Panel("Controls")
        panel.button("Forged", action=TargetAction("low", 900))
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bad.json"
            with self.assertRaisesRegex(ValueError, "configured action object"):
                workspace.write(path, panel=panel)
            self.assertFalse(path.exists())
        with self.assertRaises(ValueError):
            Panel("Controls").value("Wrong", source=motor.status_available)
        with self.assertRaises(ValueError):
            Panel("Controls").indicator("Wrong", source=motor.reported_actual_ticks)
        with self.assertRaises(ValueError):
            Panel("Controls").button("String", action="low")

    def test_bounds_and_labels_are_checked_before_output(self):
        workspace = MotorWorkspace("Bench", 100, (TargetAction("low", 400), TargetAction("high", 600)))
        for label in ("", " \t", "x\n", "é" * 61):
            with self.assertRaises(ValueError):
                Panel(label)
        for count in (0, 17):
            panel = Panel("Controls")
            for _ in range(count):
                panel.value("Position", source=motor.reported_actual_ticks)
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "bad.json"
                with self.assertRaises(ValueError):
                    workspace.write(path, panel=panel)
                self.assertFalse(path.exists())


if __name__ == "__main__":
    unittest.main()
