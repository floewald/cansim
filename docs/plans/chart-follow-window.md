# Follow-window chart checkpoint

Branch: `codex/chart-follow-window`, based on `8d64fb1`.

## Outcome and non-goals

Add a presentation-only trailing time window to the shared chart. Controls:
Follow latest, Pause following, Resume following, Fit history, and 1/5/10/30 s
windows. Physical charts initially follow a 10 s window; completed virtual
Analysis initially fits loaded history. Following advances with received sample
time, not wall time: it never asserts freshness or fills a silent period with
invented observations. Pausing freezes only the viewport, not intake or storage.

Each physical continuity group retains its own relative clock; never follow
across resets/gaps by inventing a global axis. Only received markers inside the
viewport are interactive. Clip display connectors at the plot boundary without
inventing boundary samples. Raw data, selection IDs and legend values remain
retained evidence; the legend does not become a cursor-value inspector.

No pan/zoom, overlay, recording changes, firmware/serial access, generic TX or
indefinite capture in this checkpoint. Long-running recording is a distinct
milestone, not a side effect of a moving x-axis.

## Evidence matrix

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Follow moves a fixed-width sample-time window; pause freezes it and resume catches up. | Pure model and actual component-hook tests with explicit new samples, not wall-clock waits; invalid times ignored. | Native live rendering and freshness. |
| View filtering does not discard evidence or create samples. | Marker range, raw identity, offscreen cursor, step/linear clipping and discontinuity tests; input remains unchanged. | Representative-load throughput or indefinite history. |
| Presentation controls never stop intake or change authority. | Existing H1/H2 polling/guard regressions and bridge refusal; no new backend call. | Physical TX/actuator acceptance. |

## Verification and handoff

TDD: shared chart tests first, then physical-chart/H1/H2/bridge regressions.
Frontend build, docs and diff check once at completion. One focused read-only
review checks frozen viewport, source-clock separation and evidence clipping;
stop after actionable findings/pass. Optional browser preview verifies the
controls with historical cached data, not live hardware proof.

- [x] Red/green model and component controls.
- [x] Physical integration and focused guards.
- [x] Targeted review and final gates.
- [x] Documentation, verified commit checkpoint and honest remaining work.

The new focused test first failed because the viewport model did not exist,
then passed with the actual component's controlled hooks. It checks a moving
15–25 s sample stream, frozen/resumed coordinates, fit, selectable durations,
out-of-window cursor/marker filtering, original raw links, unchanged inputs,
step/linear edge context, and continuity gaps without invented boundary markers.

Focused gates passed: chart-viewport, chart, physical-chart, H1, H2, shell and
bridge regressions, plus TypeScript/Vite build and documentation validation.
The one read-only reviewer found no actionable P1/P2 provenance, clipping or
authority findings. No Rust, firmware or serial behavior was changed.

Real browser preview verified one-second following, pause with continued
cached trace paging (four to thirteen frames), resume and fit without dropping
raw rows. The initial smoke driver assumed sixteen frames and timed out; the
cached example contains thirteen, and the corrected assertion passed. Its
one-second source duration cannot itself prove a trailing window moving beyond
one second; that is covered by the deterministic longer-sample component test.
The inspected screenshot is locally saved as
`output/playwright/chart-follow-2026-10-09.png` (ignored). A favicon 404 remained;
no application runtime error was observed. Browser data is completed virtual
history, not live ESP traffic. No hardware or native window was exercised.

The [time-navigation follow-up](chart-time-navigation.md) adds button/keyboard
pan/zoom, reset and help; mouse gestures and value-axis controls remain later.
Resume with one selected interaction checkpoint, H3b rejection-reason
diagnostics, or an opt-in native ESP acceptance run. Do not reimplement following or mark long-running
recording complete: M2a/R2L is now separately indexed and still needs its own
storage/workload decisions and plan.
