# Virtual graphics focus

Base `96e1ac5`, branch `codex/linked-workbench-focus`. This independent
software-only slice follows merged PR110 while the separate Rust gateway/HIL
investigation remains unmerged. The aim is a calmer, more legible virtual
Graphics pane in the linked workbench, without guessing at a complete redesign.

## Acceptance

- In compact virtual Graphics, Signals and Time navigation are discoverable but
  closed initially; current time-view state and follow/pause remain visible.
  Fit, duration, pan, zoom and reset remain available and keep their behavior.
- The original, non-compact charts retain their controls and layout. Chart
  markers, source labels, raw selection, and the host lifecycle/fault state do
  not change; changing the view never issues an application operation.
- Virtual position and target use the existing light/dark signal palette,
  with readable text labels as well as color. Check both themes in a populated
  virtual rendering, and document any native or geometry limitations.
- Focused chart/virtual regressions and the frontend build/full aggregate pass;
  docs and diff checks pass. No hardware, serial or physical control.

## AI/API impact and limits

Presentation-only: no new definition, execution, data or authorization
capability; the shared native/MCP owner and structured operations are unchanged.
No authoring or physical API parity is claimed. This is a visual iteration,
not CANoe equivalence, a user study, or a final color/design decision.

## Receipt — 2026-10-28

- Chart regression failed on the missing compact time disclosure, then passed.
  It checks folded controls, visible mode/follow, pan/zoom mode feedback and
  preservation of source samples. Virtual workspace/shared-owner/recording
  regressions passed, including uncertainty and pending/failed status. The
  virtual fixture checks that both series use the theme palette.
- Reference Node24.21.0/npm11.19.0 clean install, build and full frontend
  aggregate passed; `target/cansim/validation/1793178423879853000-9430-0/receipt.tsv`
  ends in `final passed` with unchanged sampled Git state. Tests ran on base
  plus the working diff; this receipt is documentation-only.
- A populated synthetic virtual Graphics component was rendered in a browser
  in light and dark themes with a640px pane; both signal colors, labels, folded
  toolbar, opened time menu and signal legend were inspected. Screenshots are
  local ignored artifacts under `output/playwright/virtual-graphics-*.png`.
  The plot still needs horizontal scrolling for its full axis at that width.
  This is not a native-window walkthrough, connected-hardware evidence, a
  contrast audit, or user validation. Browser's only console error was the
  temporary fixture's missing favicon. Temporary fixture and server removed.
- No application, native or MCP service changed. No serial access, hardware
  command or AI grant. The other worktree and primary HIL edits stay separate.

Next: review the visual direction with the user in a real virtual exercise;
linked trace selection and broader workbench layout remain separate backlog work.
