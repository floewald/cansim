# Earlier samples missing from the live chart

An operator reported this symptom on 2026-11-04 in the Cansim Fresh
physical workbench. The cause remains open. This record preserves the
observation from `codex/physical-chart-history-report` at `388dfe6`.

## What the operator saw

Points appeared on the chart and then seemed to disappear. The screenshot
shared in chat covered roughly 317.4–322.4 seconds of device time. Target
samples at 600 ticks were visible near the right edge. Much of the earlier
window was blank. Model position and Target were both enabled and their
latest displayed values were 600 ticks. The UI showed both **Capturing**
and **source no longer healthy**.

The operator reported that the servo was disconnected. The screenshot alone
cannot establish the cause, which earlier points were received, or whether
the recording was finalized. The exact build, recording path and raw capture
are unknown. The screenshot is outside this repository.

## What would distinguish a display gap from data loss

If the original recording becomes available, inspect a copy offline. Match
the time interval, selected series, follow or pan state and retention limits
to the recorded event sequences, sample counts and source-health timestamps.
Compare that interval in the live view and the reopened recording. Keep
rolling-window eviction, a genuine source gap and a display defect as separate
possibilities. Leave missing observations visible as gaps.

Once the failing layer is known, test it with recorded facts, an expected
eviction, a genuine gap and source failure. Compare any corresponding API
view to the same evidence. The report adds no runtime or AI/API behavior
and provides no authority to open a device, reconnect or repeat a capture.
