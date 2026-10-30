# Editor-only names: the generator supplies the live definitions.
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from definitions import CyclicMessage, MotorWorkspace, Signal, TargetAction

# The generator supplies definition names; the imports above are for static checking.
low = TargetAction(id="low", target_ticks=400)
high = TargetAction(id="high", target_ticks=600)
workspace = MotorWorkspace(
    name="Servo panel bench",
    status_period_ms=100,
    actions=(low, high),
)
