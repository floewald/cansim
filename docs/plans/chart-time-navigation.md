# Chart time navigation checkpoint

Base: `c9f4577`, continuing on `codex/hil-fault-bench` by the user-selected
chart follow-up. Keep one integration line rather than another stacked branch;
main integration remains separately approval-gated. Recording work remains
queued, not cancelled by this presentation-only checkpoint.

## Outcome and non-goals

Extend the implemented [follow window](chart-follow-window.md) with explicit
earlier/later pan, zoom in/out, reset-time and keyboard equivalents. Pan moves
one quarter of the current width; zoom uses its midpoint. Manual navigation
freezes following until Resume. Home fits loaded history; Reset time restores
the chart's original fit/follow mode and 10-second follow duration.

Keep coordinates non-negative and finite. Minimum width is 1 ms; maximum
zoom-out extent is the larger of loaded history and the selected follow width.
Pan cannot leave that extent. A startup follow window can contain blank future
space; that is not received evidence or a silence/freshness classification.
Growing input does not shift a manually frozen range. Each physical continuity
chart keeps its own clock; no shared global timeline is invented.

Fast presentation lane with TDD for transform behavior. No mouse drag/wheel,
value-axis editing, overlay, docking, recording/storage, firmware, hardware
access, new backend call or high-rate performance claim in this checkpoint.

## Acceptance and evidence

| Check | Smallest evidence / near miss | Still unproven |
| --- | --- | --- |
| Pan/zoom are bounded, finite and preserve source data. | Pure model tests, invalid factors, zero/start/end boundaries and repeated minimum-width zoom. | Indefinite recording or representative-load rendering. |
| Manual navigation freezes; resume catches up; reset restores the per-chart default. | Real component-hook tests with explicitly appended samples. | Native live ESP rendering. |
| Buttons and keyboard operate the same range. | Component handlers; marker keys and modified shortcuts do not navigate. | Desktop-specific gesture conventions. |
| Only real in-window markers remain selectable; raw cursor identities survive transforms. | Component/geometry tests and unchanged input assertions. | Cursor-value inspector or generic signal decoding. |
| Controls remain local to the chart and explain their behavior. | Shared chart, physical chart, H1/H2 guard tests and frontend build; one bounded read-only review of range/evidence semantics. | HIL control, physical capture completeness and browser gesture acceptance. |

## Progress / resumption

- [x] Failing model and component tests, then bounded transforms/controls.
- [x] Focused chart and H1/H2 regressions, frontend build, docs/diff checks.
- [x] Targeted review and documentation; verified commit/push is the final step.

Next focused command: `npm --prefix apps/cansim-desktop run test:chart-viewport`.
Do not repeat the completed sample-time following implementation. The separate
[mouse/trackpad checkpoint](chart-pointer-navigation.md) is now implemented;
optional layered value axes remain open. The design discussion below is deferred
by the user while independent software work continues.

## Requested design checkpoint after mouse/trackpad navigation

Update 2026-10-09: the user deferred this discussion to continue independent
software items. [Stacked readability](chart-stacked-readability.md) followed;
the controls below remain undecided, not an automatic implementation task.
The [UI/UX skill discovery note](latest-message-monitor.md#uiux-skill-discovery-note--2026-10-09)
records optional design aids for this later discussion; none were installed.

Before adding more chart controls, discuss and rework their presentation. The
current equal-weight boxed buttons are functional placeholders, not an accepted
final design. Compare a compact chart-local toolbar with a small ribbon in the
subwindow header; neither option is selected yet.

Group navigation, fit/reset and follow/pause by purpose. Evaluate distinct
momentary actions versus visible active modes, compact icons with tooltips and
accessible names, and which advanced controls belong in a menu. Keep keyboard
equivalents and readable state feedback; do not rely only on colour. The design
must work in light/dark mode and future docked/detached panes. Review a small
visual proposal with the user before replacing the controls. No toolbar/ribbon
redesign is part of the upcoming gesture slice.

## Evidence — 2026-10-09

The focused test first failed at the absent `panChart` function, then passed
with bounded transforms and real component-handler wiring. It covers frozen
coordinates with new samples, resume/default reset, invalid factors, minimum
width, start/end bounds, equivalent button/keyboard transforms, child/modified
key refusal, unchanged retained samples and preserved signal visibility.
Chart, physical-chart, H1 and H2 regressions and TypeScript/Vite build passed.
One bounded read-only review found no actionable P1/P2 range/evidence or
keyboard-routing issue. No Rust, firmware, adapter or authority change exists.

The existing software-only preview was reused at 1440×1050. With eight loaded
historical frames, Zoom in showed 150–450 ms; focused ArrowRight moved to
225–525 ms. Loading four more frames left that frozen range unchanged. After
refocusing the SVG, Home fitted 0–900 ms. The first Home attempt correctly did
not navigate while the paging button owned focus; this was driver setup, not
an application fault. A screenshot was visually inspected at ignored
`output/playwright/chart-time-navigation-2026-10-09.png`. The existing favicon
404 was the only console error. Initial sandbox server/network access failed;
cached tooling outside the sandbox reused the existing preview without
terminating its owner or installing a package.

This is Chromium evidence with completed Rust virtual history, not live
simulation, native Tauri focus, high-rate rendering, recording durability or
ESP reception. The earlier long-sample deterministic tests remain the evidence
for windows advancing beyond the preview fixture's short duration.
