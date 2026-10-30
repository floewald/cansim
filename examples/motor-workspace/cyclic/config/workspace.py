# Editor-only names: the generator supplies the live definitions.
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from definitions import CyclicMessage, MotorWorkspace, Signal, TargetAction

# First rest-bus example: only the motor-target-v1 command layout is supported.
target = Signal(name="Target position")
command = CyclicMessage(name="MotorCommand", signal=target, period_ms=20)
low = TargetAction(id="low", target_ticks=400)
high = TargetAction(id="high", target_ticks=600)
workspace = MotorWorkspace(
    name="Cyclic virtual motor bench",
    status_period_ms=100,
    actions=(low, high),
    cyclic_command=command,
)
