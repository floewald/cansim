"""Build-time definitions for the WT1 virtual motor tracer, not a live SDK.

Running this module defines no traffic. Explicit write() produces inert JSON;
the native workspace reader is the authoritative validator before execution.
"""

from dataclasses import dataclass
import json
from pathlib import Path


@dataclass(frozen=True)
class TargetAction:
    """One fixed target in fixture ticks (0..1000), not degrees or hardware IO."""

    id: str
    target_ticks: int


@dataclass(frozen=True)
class MotorWorkspace:
    """The small built-in native model; no Python callbacks run during simulation."""

    name: str
    status_period_ms: int
    actions: tuple[TargetAction, TargetAction]

    def write(self, output: Path) -> None:
        """Create a new definition, never overwrite user material or execute it."""
        if type(self.status_period_ms) is not int or not (
            10 <= self.status_period_ms <= 1000 and self.status_period_ms % 10 == 0
        ):
            raise ValueError("status_period_ms: use 10..1000 in 10 ms increments")
        if len(self.actions) != 2:
            raise ValueError("actions: exactly two named targets are supported")
        for action in self.actions:
            if type(action.target_ticks) is not int or not 0 <= action.target_ticks <= 1000:
                raise ValueError(f"{action.id}.target_ticks: use 0..1000 fixture ticks")
        document = {
            "version": 1,
            "profile": "motor-target-v1",
            "mode": "virtual",
            "name": self.name,
            "status_period_ms": self.status_period_ms,
            "actions": [
                {"id": action.id, "target_ticks": action.target_ticks}
                for action in self.actions
            ],
        }
        encoded = json.dumps(document, ensure_ascii=False, indent=2) + "\n"
        with output.open("x", encoding="utf-8") as destination:
            destination.write(encoded)
