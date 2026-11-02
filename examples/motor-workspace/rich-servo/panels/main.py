# Generator-provided definitions; no runtime callbacks or hardware permissions.
from typing import TYPE_CHECKING
if TYPE_CHECKING:
    from definitions import Panel, motor
    from editor_types import actions

panel = Panel(title="Motor controls")
panel.target_input("Target", id="target", minimum=400, maximum=600, step=5, initial=500)
panel.button("Low · 400", action=actions.low)
panel.button("High · 600", action=actions.high)
panel.gauge("ECU model position", source=motor.reported_actual_ticks)
panel.value("ECU reported target", source=motor.reported_target_ticks)
