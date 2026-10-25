# Definition names are supplied by the explicit generator; no runtime imports.
low = TargetAction(id="low", target_ticks=400)
high = TargetAction(id="high", target_ticks=600)
workspace = MotorWorkspace(
    name="Servo panel bench",
    status_period_ms=100,
    actions=(low, high),
)
