# Browser preview and engineering chart

## Scope

Provide screenshots/visual iteration without unlocked native UI or hardware.
Use the same React workbench and chart in browser and Tauri. Generate bounded
preview reports from the real Rust application virtual presets, not browser
motor physics or invented CAN samples. Preview uses completed historical
snapshots, never claims live simulation, real ESP reception or ARXML decoding.

An explicit `?preview=1` bridge admits only cached virtual preset/read-page
requests. Every hardware, recording mutation and unknown command is refused
before desktop invoke; Operate has no physical controls in preview. Native
invoke remains unchanged. Generated JSON is local ignored data, not a new
public interchange contract or HTTP hardware gateway.

One reusable chart renders bounded series in separate lanes, labelled time
grid, sample markers (including unchanged values), step or linear connectors
only within a continuity segment, a right-side checkbox legend and selected
raw-sequence cursor. Position comes from the fixture's typed status decoder;
command signals retain their DBC provenance. Initial scales/colours are fixed
presentation defaults, not user signal settings or a generic database.

No docking library, detached windows, live recorder, generic sender, hardware
action or LIN implementation in this slice. LIN follows user acceptance of the
UI: a separately scoped virtual LIN contract/model and tests, not CAN frames
with a LIN flag or a physical LIN support claim.

## Evidence matrix

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Rust owns preview data. | Bounded export from both existing virtual presets and DTO position tests. | Live browser simulation or public snapshot schema. |
| Preview cannot reach hardware. | Bridge tests refuse physical/unknown commands without invoking native; browser Operate has no controls. | Native authority/session lifecycle unchanged by this slice. |
| Chart preserves observed semantics. | Pure geometry/component tests: unchanged points, segment/time-reset breaks, step/linear selection, empty/non-finite data, independent scales and raw links. | Representative high-rate rendering or hardware timing fidelity. |
| UI is visually inspectable. | Real headless browser interactions/screenshots in dark/light, legend and trace cursor. | Native window/docking/physical CAN proof. |

Branch `codex/browser-chart-preview`, based on `25fef8c`. TDD for chart and bridge,
focused Rust projection/export tests and frontend regressions/build. One
read-only review checks preview authority and misleading chart/source semantics.
Run final desktop tests/lint and docs gate once, not the whole engine suite.
Use Playwright CLI for visual checks. Screenshots in ignored `output/playwright/`.

## Checkpoints

- [x] Rust snapshot export and browser-only read bridge.
- [x] Shared chart and linked virtual trace integration.
- [x] Focused evidence/review, visual screenshots and documentation.
- [x] Local delivery gates passed; commit/push on the named feature branch.
- [x] User accepts the stacked-chart direction and proposed interaction convention.

## Delivery evidence · 2026-10-08

Desktop Rust tests: 16 passed. Frontend bridge, chart, shell, Hardware and H2
regressions passed, as did TypeScript/Vite build, Rust formatting/Clippy and the
offline docs gate. One targeted read-only review found no new P1/P2 issues for
preview authority, position provenance or connector continuity.

Headless Chromium exercised the actual React UI at 1440×1050: loaded all 13
forward/stop/reverse frames, selected marker → raw row and raw row → marker,
enabled the Direction lane, switched themes, and checked that Operate had no
Arm controls and Hardware Refresh was disabled. The images are local ignored
artifacts: `output/playwright/engineering-chart-dark.png` and
`output/playwright/engineering-chart-light.png`. This does not prove native
window/docking behavior or hardware communication. Browser console had only a
missing favicon resource error, not an application exception.

Visual inspection exposed a pre-existing serialized enum field-name mismatch
that displayed `undefined` for the decoded command name. A red-first Rust JSON
regression reproduces it; the repaired camelCase field now displays
`MotorCommand`. See the harness lesson on serialized DTO contracts.

Next: separately scope live H1/H2 chart migration and dockable layout. Initial
UI acceptance is recorded; LIN still follows a usable CAN workbench, not merely
acceptance of a screenshot.

## Accepted follow-up direction

Stacked is the default, with minimum lane heights and vertical scrolling rather
than squeezing many signals. An optional overlay shares the time axis while
each signal retains its own vertical range/offset. Show the selected signal's
axis, colour and unit explicitly. View transforms never change source values.

The agreed initial mouse convention is: marker click selects raw evidence;
background drag pans shared time; wheel over the plot zooms time around the
pointer; axis drag pans that signal's value range; wheel over a vertical axis
zooms only that signal; double-click fits that axis. Provide visible Fit time,
Fit values, Reset view and interaction help. Resolve click/drag thresholds,
trackpad gestures and keyboard equivalents in the implementation slice.

Follow windows, time navigation, pointer gestures and
[minimum-height scrolling](chart-stacked-readability.md) now have separate
software checkpoints. Value-axis controls and overlay remain accepted direction,
not implemented interactions. Keep live receive integration, docking and
representative-load work separately verifiable. Debugger/call-stack/breakpoint integration remains
later than the CAN workbench and initial LIN slice (backlog L10).
