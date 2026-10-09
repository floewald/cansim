# Chart pointer navigation checkpoint

Base: `4ff26b2` on the existing `codex/hil-fault-bench` integration line;
continue the user-selected chart work without another stacked branch. No main
merge or hardware action. Preserve the existing button/keyboard transforms.

## Contract and scope

- Primary mouse/pen background drag pans shared time after 4 CSS pixels of
  horizontal movement. Use one start-of-gesture window/extent so incoming
  samples and repeated moves cannot compound motion. Capture/release the
  pointer; cancellation, lost capture and unmount end the gesture.
- Marker presses do not initiate pan. A drag ending over a marker cannot select
  it. A subsequent marker click or keyboard selection still works.
- Wheel/two-finger vertical scrolling inside a plotted lane zooms time around
  the pointer. Normalize pixel/line/page deltas and cap each event's scale.
  Use a non-passive native listener to prevent simultaneous page scrolling.
  No zoom on non-cancelable, invalid, horizontal-only or modified wheel events,
  or over axis/legend/lane gaps. Ctrl/Meta/Alt/Shift gestures remain host-owned;
  synthesized Ctrl-wheel pinch is not chart zoom in this slice.
- Coordinates use the SVG screen transform, not a fixed browser width. Manual
  motion freezes only viewport state; pan/zoom retain existing non-negative,
  minimum-width and loaded-history/follow-width bounds. Each physical chart
  retains its separate continuity clock.

Fast UI lane with TDD and one bounded interaction/evidence review. No touch
drag, axis/value editing, overlay, toolbar redesign, new backend/authority
calls, recording changes, firmware or hardware access. Native Tauri and
representative-load acceptance remain separate.

## Acceptance

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Pointer zoom preserves the pointed time except at bounds. | Pure transform tests at both edges, midpoint and invalid anchors. | Native platform gesture delivery. |
| Drag is thresholded, absolute and stable while samples arrive. | Listener tests with fixed source snapshot, resize transform and repeated moves. | High-rate rendering responsiveness. |
| Marker selection survives drag/cancel/reconnect of listeners. | Real subscription tests for click suppression, new press, keyboard click, capture/cancel and cleanup. | Native hardware/window control. |
| Wheel only consumes eligible plot input. | Pixel/line/page, invalid/modified/non-cancelable and out-of-plot tests; passive flag and cleanup assertions. | Physical trackpad devices beyond browser event smoke. |
| Chart integration changes view only. | Chart/viewport/physical/H1/H2 regressions, build, browser DOM interactions, docs/diff checks. | Live ESP, source completeness or indefinite capture. |

## Checkpoint

- [x] Red-first transforms and listener tests; implement bounded interactions.
- [x] Shared component wiring and focused regressions/build.
- [x] Bounded review and browser gesture smoke; document limits.
- [x] Verified commit/push checkpoint; current-work pointer updated.

## Evidence — 2026-10-09

- Red: anchored-transform test failed with midpoint-only zoom; subscription test
  failed because the gesture module was absent. Green: gesture, viewport, chart,
  physical-chart, H1/H2 and shell regressions; frontend TypeScript/Vite build.
- One independent read-only interaction review found no actionable P1/P2.
  Fake capture tests do not prove native event ordering; component-element
  tests stub effects. Rebinding also has a direct subscription regression.
- Chromium on the existing local historical Rust preview: real wheel zoom
  shrank the range without page scrolling; real drag shifted it by the expected
  displacement. Pointer-time assertions allow 0.5 ms for screen-pixel and
  displayed-tick rounding in this short fixture. The first over-strict 0.01 ms
  assertion failed on rounding, not an implementation change.
- Real React marker click/Enter retained raw selection. Hiding all signals
  unmounted the SVG; showing one again restored wheel navigation (0–300 ms
  became 24.258–269.877 ms). No app console error beyond the existing favicon
  404 was introduced. Existing user preview server was reused, not restarted.
- No native Tauri, physical trackpad/pen, ESP transmission, high-rate rendering,
  source completeness or indefinite-recording acceptance is claimed.

Next focused check: `npm --prefix apps/cansim-desktop run test:chart-gestures`.
The user subsequently deferred the
[toolbar/ribbon design discussion](chart-time-navigation.md#requested-design-checkpoint-after-mousetrackpad-navigation).
[Stacked readability](chart-stacked-readability.md) followed without changing
the buttons; this deferral does not authorize an automatic visual redesign.
