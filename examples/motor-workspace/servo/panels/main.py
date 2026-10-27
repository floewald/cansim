# Only presentation: no lifecycle commands, callbacks or hardware selection.
panel = Panel(title="Servo controls")
panel.button("Low preset", action=actions.low)
panel.button("High preset", action=actions.high)
panel.value("Requested target", source=motor.requested_target_ticks)
panel.value("Reported target", source=motor.reported_target_ticks)
panel.value("ECU-reported model position", source=motor.reported_actual_ticks)
panel.indicator("Status received", source=motor.status_available)
