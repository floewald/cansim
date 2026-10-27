"""Explicitly execute two trusted authoring entrypoints and create inert JSON.

No directory scanning or runtime Python: the native app reads only the output.
"""
import argparse
from pathlib import Path
import runpy
from types import MappingProxyType

from definitions import MotorWorkspace, Panel, TargetAction, Signal, CyclicMessage, motor


class ActionReferences:
    def __init__(self, actions):
        self._actions = MappingProxyType({action.id: action for action in actions})

    def __getitem__(self, name):
        try:
            return self._actions[name]
        except KeyError:
            raise ValueError(f"actions.{name}: no configured action with this ID") from None

    def __getattr__(self, name):
        return self[name]


def generate(directory: Path, output: Path) -> None:
    config = runpy.run_path(str(directory / "config" / "workspace.py"), init_globals={
        "MotorWorkspace": MotorWorkspace, "TargetAction": TargetAction,
        "Signal": Signal, "CyclicMessage": CyclicMessage,
    })
    workspace = config.get("workspace")
    if not isinstance(workspace, MotorWorkspace):
        raise ValueError("config/workspace.py must define workspace = MotorWorkspace(...)")
    layout = runpy.run_path(str(directory / "panels" / "main.py"), init_globals={
        "Panel": Panel, "actions": ActionReferences(workspace.actions), "motor": motor,
    })
    panel = layout.get("panel")
    if not isinstance(panel, Panel):
        raise ValueError("panels/main.py must define panel = Panel(...)")
    workspace.write(output, panel=panel)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    try:
        generate(args.workspace, args.output)
    except (OSError, ValueError, TypeError, AttributeError) as error:
        parser.exit(1, f"workspace generation: {error}\n")
