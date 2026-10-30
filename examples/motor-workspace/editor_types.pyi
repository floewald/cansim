"""Static hints for the two bundled example panels, not a runtime module.

The sample actions are low/high. Other action IDs are dynamic and validated
by the generator; this stub does not infer them from a workspace file.
"""
from typing import Protocol
from definitions import TargetAction

class ExampleActions(Protocol):
    low: TargetAction
    high: TargetAction
    def __getitem__(self, name: str) -> TargetAction: ...

actions: ExampleActions
