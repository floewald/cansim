# Editor-only names: the generator supplies the live bindings.
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from definitions import Panel, motor
    from editor_types import actions

panel = Panel(title="Cyclic target input")
panel.button("Stage low target", action=actions.low)
panel.button("Stage high target", action=actions.high)
panel.value("Staged target", source=motor.requested_target_ticks)
panel.value("Reported target", source=motor.reported_target_ticks)
panel.value("Model position", source=motor.reported_actual_ticks)
panel.indicator("Status received", source=motor.status_available)
