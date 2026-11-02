# Plans

Store short, reviewable plans for non-trivial or risky implementation slices in
this directory. Plans describe the contract before code; execution history
belongs in commits, pull requests, and issue discussions.

Resume through the [current-work handoff](current-work.md), then its selected
slice plan. Use the [MVP milestone roadmap](mvp-milestone-roadmap.md) for the
broader delivery sketch. The [backlog](../backlog.md) remains the authoritative
item index; do not read every historical plan before a bounded change.

The [servo workbench cycle](servo-workbench-cycle.md) is the current fresh UI
trial: one inert project through gateway setup, panel authoring, virtual
rehearsal and guarded panel-driven physical operation.

The [Python-defined servo-panel slice](python-defined-servo-panel.md)
implements separate config/panel authoring, inert native validation and a small
configurable renderer. Host-owned lifecycle and physical authority remain
separate; a general editor and arbitrary model execution remain later work.

The [first virtual automation/MCP tracer](virtual-automation-mcp.md) adds a
separate process-owned virtual session over local stdio, read-only by default.
It does not attach to the desktop owner or expose any hardware operation.

The active [shared-session track](shared-live-session.md) now includes the
[connection ownership/stress checkpoint](connection-ownership-foundation.md)
before duplex workers, followed by the
[incremental H2 state prerequisite](incremental-h2-state.md) and the supplied-port
[background duplex component](background-duplex-owner.md) and its
[ESP binding/early HIL checkpoint](esp-h2-duplex-binding.md). It also records the user-selected recording size and
rotation direction; neither a reservation nor a plan proves native multi-device
or long-duration recording support.

The [demo delivery checkpoint](demo-delivery-checkpoint.md) separates the fixed
TX/RX/recording demo from long-running recording and later panels/rest-bus
authoring, with effort ranges and the next audit-failure decision. Inspect
current-work/Git before treating its implementation estimates as ready work.

The [startup evidence-readiness checkpoint](startup-evidence-readiness.md)
records the current HIL finding, harness correction and return to that track.
Diagnostic repairs and synthetic containment checks do not close its root cause.
The [bounded serial diagnostic slice](bounded-serial-diagnostics.md) adds
opt-in original I/O evidence to the existing bench before that next capture.

The [workbench window shell](workbench-window-shell.md) records the accepted
workspace grouping, theme hierarchy and multi-monitor requirement, plus the
first presentation-only checkpoint and remaining chart/detachment slices.
