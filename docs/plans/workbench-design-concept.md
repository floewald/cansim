# Workbench design concept

Branch `codex/linked-workbench-focus`, base `96e1ac5`. User feedback on
`bb8f95e`: moving individual chart controls into a triangle still leaves the
working data and controls embedded together. The user requests a dedicated
command area, familiar VS Code/Office/CANoe-inspired hierarchy and a design
process that improves learning and evaluation. Explore dark and light themes.
The prior checkpoint remains historical, not approval of its UI direction.

## Acceptance

1. A standalone, offline concept depicts a populated virtual workspace with a
   distinct top command area, work panes and clear source/lifecycle status.
   It offers browser-visible and wide arrangements of the same concept for review.
2. Light and One Dark–inspired dark themes retain readable text, signal
   identity and explicit state labels. Essential actions and fault/connection
   examples do not rely on color alone. Synthetic/inert behavior is obvious.
3. Review the actual browser rendering at desktop and narrow widths, test
   local preview switches, and document limitations. No native service,
   serial access, connection, recording, control, or physical permission.
4. Add a reusable, short workbench-design practice and a discoverable skill
   routing to it, with no replacement of harness or safety requirements.

AI/API: **no product capability change**. The offline concept communicates
existing intent only and adds no execution or authoring surface. A future
implementation must use existing shared services, cover changed intent and
record bounded gaps. No new AI or physical access is granted.

## Review boundary

The user decides whether either layout and palette is a useful direction; this
concept is not a shipped UI or proof of user acceptance. Production redesign,
actual fault behavior, native visuals and physical validation remain separate
slices. Preserve the separate HIL branch and primary worktree changes.

## Evidence — 2026-10-28

- The standalone [concept](../design/workbench-concept.html) uses only local
  HTML/CSS/JS and illustrative data. Theme, arrangement, command context and
  fault example change local display state only; run and physical controls are
  disabled. The sample selected status and bytes are consistent (450 and 600
  ticks). The graph is illustrative, not an engine fixture or raw recording.
- Browser checks at1440×900 and800×900 inspected the dark/light views, both
  arrangements, context changes and a visible fault example. At390px the
  navigation is hidden, inspector stacks below and the chart needs horizontal
  scrolling: desktop is the intended review size. Screenshots are ignored
  `output/playwright/concept-*.png`. Browser-only favicon404; no application
  errors observed. The local server and browser were closed. No native-window,
  hardware, real run, complete accessibility audit or user-study claim.
- Explicit text/foreground pairs on pane backgrounds measured at least4.5:1
  for both theme text, muted text and fault text; the two light signal colors
  also exceed4.5:1. This is not a comprehensive contrast audit.
- Skill Creator structural validation passes; manually reviewed the three
  workbench-design routing scenarios against the guide and unchanged hardware
  rules. A fresh-context scenario evaluator and runtime discovery in a new
  session were not run. `cargo xtask docs` and `git diff --check` pass.

The two arrangements differ only in whether the workspace browser is visible;
this does not compare alternative ribbon structures. Next: user review of the
command grouping and both themes, then a separately planned production slice.

## Activity-bar iteration

User likes the existing left-side workspace icons and asks to try them with
the dedicated top command area. Keep Hardware, Bench, Operate, Analysis and
Settings recognizable with labels. In the concept, choosing an area changes
only the illustrative browser; the chart, trace, Run/Stop strip and example
fault stay in place. A browser toggle makes the wide view explicit. Check both
themes, navigation, fault persistence and narrow layout in the browser. No
native integration, actual session switch or authority change is implied.

Browser review: at1440×900, the dark layout shows the labeled activity bar
and open Bench browser; light shows the wider layout with the browser hidden.
At1180×820 and390×850, the example fault remains above the panes and the
sidebar/inspector stack as space narrows. Tested Hardware/Analysis selection,
opening the browser from wide view, hiding it, and retaining the synthetic
chart, Stop control, selected raw frame and fault label. At390px the chart and
trace need horizontal scrolling and the page is tall; this is not mobile
acceptance. Screenshots: `output/playwright/concept-activity-{dark,light,fault,small}.png`.
Browser console showed only the local fixture favicon404. Browser/server closed.
No product behavior, services, AI/API permissions or hardware changed.

## Signal legend feedback

The accepted direction includes a directly selectable legend: each signal name
uses its line's color and has a clear, square checkbox. The legend is beside the plot and
shows last-loaded value, unit, time and raw reference. The concept demonstrates
visibility toggles only; this does not alter underlying data or select raw
evidence. See the [implementation checkpoint](linked-workbench-implementation.md#signal-legend-feedback--2026-10-28)
for production status and evidence.
