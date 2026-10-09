# Stacked chart readability checkpoint

Base: `0310689`, continuing `codex/hil-fault-bench` to avoid another stacked
branch while main integration awaits approval. The user deferred the
toolbar/ribbon discussion; keep existing controls unchanged. This delivers the
already accepted W3a minimum-lane-height/scrolling requirement.

## Scope and acceptance

Fast presentation lane: one shared scroll surface around the plot, not another
chart renderer. Keep the SVG's 138-unit lane spacing and a 720 CSS-pixel minimum
width (about 118 screen pixels per lane). Cap plot and legend height at the
smaller of 60 viewport-height percent and 560 pixels. Narrow panes scroll
horizontally rather than shrinking labels/lanes further. These are provisional
layout defaults, not persisted user preferences.

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| More signals preserve full lanes and all raw markers. | Real component test with 12 independent series, unchanged source data and hide/show of the final lane. | Large-corpus rendering/memory performance; no virtualization is added. |
| The plot/legend cannot expand the page indefinitely. | Browser bounds/overflow checks with four existing fixture signals at narrow/short window sizes. | Native Tauri and future docking layouts. |
| Scrolling remains keyboard accessible and distinct from time navigation. | Named focusable scroll region; browser PageDown/legend scrolling and focused SVG wheel/keyboard checks. | Physical trackpad accessibility across supported platforms. |
| Hidden/offscreen lanes retain selection and shared time. | Marker selection after scroll plus existing chart/viewport/gesture/H1/H2 regressions and build. | HIL reception and recording completeness. |

No toolbar redesign, added simulation/transport, hardware access, value-axis
controls, docking, virtualization or high-rate performance claim. The time axis
remains below the final lane; scroll to it when needed. Scrollbars or focus on
the scroll surface plus PageUp/PageDown move through lanes. Wheel inside a
plotted lane retains its agreed meaning: time zoom, not lane scrolling.

## Checkpoint

- [x] Failing multi-lane component checks, then shared scroll layout.
- [x] Focused regressions/build and browser layout/interaction checks.
- [x] Docs/diff validation and verified commit/push checkpoint.

## Evidence — 2026-10-09

- Red: the 12-series component regression failed at the missing scroll surface.
  Green: all 60 original markers remain; final-lane hide/show and selection
  preserve source data. Chart, viewport, gesture, physical chart and H1/H2
  regressions plus TypeScript/Vite build passed.
- Offline documentation validation checked 122 Markdown files; diff whitespace
  validation passed. No full Rust suite was repeated for this UI-only slice.
- One bounded read-only review found no actionable P1/P2; component tests
  alone do not establish actual browser overflow or focus behavior.
- Chromium, existing completed Rust fixture with all four signals: at 900×700,
  plot viewport 541×420 px, content 720×503 px, measured lane height 118.285 px.
  PageDown and horizontal keyboard scrolling moved the surface; a scrolled
  SpeedPercent marker still selected raw frame 3. Wheel zoom after scrolling
  changed 0–300 ms to 25.213–270.832 ms.
- At 900×400, the legend was 240 px high with 330 px of content; PageDown
  scrolled it. Focused SVG ArrowRight still panned time, not just the wrapper.
  Browser console had only the existing favicon 404.
- Screenshot: `output/playwright/chart-stacked-readability-2026-10-09.png`
  (ignored local artifact). The existing preview server was reused. No hardware
  was opened; no native/docking/high-rate acceptance is claimed.

Next focused command: `npm --prefix apps/cansim-desktop run test:chart`.
Toolbar discussion is deferred, not resolved. After this slice choose another
bounded item from the software queue or return to that discussion.
