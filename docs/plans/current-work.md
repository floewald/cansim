# Current work — resumption pointer

Updated: 2026-10-09. Inspect actual Git state before acting; this pointer is
neither a live hardware inventory nor permission to open/reset/flash a board.

## Checkpoint

- Integration source: `codex/hil-fault-bench`; code checkpoint: `3bad159`.
  Last hardware-evidence commit: `d8fa784`.
- [Bounded fault-bench checkpoint](hil-fault-bench.md) is complete: two selected
  scenarios passed, small original-byte regression retained, both boards
  restored to normal receive-only/servo-disabled profiles. See its run record
  for limits; do not repeat the completed experiments by inference.
- Completed small follow-up: documentation routing and three repository skills.
  This docs-only checkpoint stays on the same branch to avoid another stacked
  branch; it changes neither firmware nor runtime behavior.
  [Routing acceptance](../engineering/skill-routing-checks.md#initial-evaluation--2026-10-09)
  records the format/link checks and bounded fresh-context evaluation.
- The user approved integration on GitHub, then checkout/sync of local `main`.
  [PR #1](https://github.com/floewald/cansim/pull/1) preserves the accumulated
  history with a merge commit. See the
  [integration verification](main-integration-2026-10-09.md); Git/PR state is
  authoritative for whether merge/sync has completed. Start the next behavior
  slice on a new short-lived branch from synchronized `main`, not another
  stacked branch. Approval does not include branch deletion or hardware work.

## Next implementation track

The user returned to **W3a chart sliding-window/navigation** after the workflow
detour. The [time-navigation checkpoint](chart-time-navigation.md) is implemented
with presentation-only button/keyboard pan and zoom; focused tests, build,
bounded review and historical browser smoke passed. Base: `c9f4577`; continue on the existing integration branch to avoid
another stacked branch. No main merge or hardware action is implied.

The [pointer-navigation checkpoint](chart-pointer-navigation.md) is now
implemented: thresholded background pan, pointer-anchored wheel zoom, marker
guards and cleanup. Focused regressions/build and bounded review passed; the
historical browser smoke also checked real wheel/drag, marker selection and
React unmount/remount. Native Tauri/physical trackpad and load acceptance remain
unproven. No hardware was opened or changed.

The user **deferred the toolbar/ribbon discussion** to continue independent
software work. The [stacked readability checkpoint](chart-stacked-readability.md)
now preserves minimum lane height with bounded, keyboard-accessible plot/legend
scrolling. Twelve-series component tests, browser geometry/selection/scrolling,
focused regressions/build and a bounded review passed. No native/HIL/load claim.

The **W3 latest-message monitor foundation** now has a reviewed
[contract and Rust read model](latest-message-monitor.md): latest raw frame,
exact observed count in one complete virtual journal, explicit excluded
observations and virtual-time age per typed identity. Repeated queries do not
accumulate counts. It is not a physical/live-freshness model or a UI view.

The completed virtual desktop table now consumes that model alongside ordered
trace/graphics. Counts remain independent of loaded pages; raw selection labels
unloaded facts, and late old pages/failures cannot join a new session. Workspace,
DTO/export, component/bridge tests and historical browser inspection support
this checkpoint; native/HIL/load remain unproven. See the plan's desktop evidence.

The bounded **R2/M2/H2d recording-controls** work now has an application
[finite controls checkpoint](finite-recording-controls.md): explicit Stop,
separate finalization and a typed health snapshot over the existing local sink.
Nine fake-event/real-file contracts and the Rust workspace gate passed; the
bounded review's rejection/uncertainty evidence gap is covered. No physical
action or UI controls are implied. Base: `22cd35d`, same integration branch.
The user selected an app-managed default recording folder with an override in
Settings. The [storage setting checkpoint](recording-storage-settings.md) now
implements persistent native preferences, validation and explicit reset; capture
controls are not connected yet. Base: `f2a0b10`, same integration branch.
The [finite recording workspace](finite-recording-workspace.md) now owns attempt
handles, bound destinations, health and Stop/finalize/reopen independently of a
window. Fake gateway events exercise real files; no source was opened. It retains
failures and refuses unfinished replacement/automatic eviction. Base: `07d08b3`,
same integration branch. Native commands/worker ownership and fake-source UI
controls are next, consuming the preference at Start. Persistent catalog/import
and long-running capture remain separate.
Physical latest-message continuity,
retention and clocks require a separate plan. The
[toolbar/ribbon design](chart-time-navigation.md#requested-design-checkpoint-after-mousetrackpad-navigation)
and optional layered value axes remain separate. Recording stays
queued as **R2/M2/H2d: finite controls, health and recorded analysis**, then
**R2L/M2a: long-running recording**. Start from the
[backlog triage](../backlog.md#next-slice-triage--2026-10-09) and
[milestone roadmap](mvp-milestone-roadmap.md). The
[physical recorder lifecycle](physical-recording-lifecycle.md) and
[passive stream capture](passive-stream-capture.md) describe completed lower
layers, not a finished native recording workspace. Select a new bounded R2
UI plan before implementation; do not restart those completed lower layers.

Next safe inspection: `git status --short --branch`, then the finite-workspace
and storage-settings plans. Focused workspace command:
`cargo test -p cansim-application --test finite_recording_workspace_contract`.
Prepare a bounded native ownership/controls plan; do not repeat lower-layer work.

## Still open / not implied

- H3b: historical startup/missing-first-reply cause; rejected raw ingress is
  needed for the next discriminating check.
- H2: mixed-valid/error serial read-batch evidence loss; not repaired by the
  H1 fault-bench acceptance.
- Native UI/HIL walkthrough, generic physical TX, servo motion, LIN and other
  adapters/protocols remain separate work. Servo was absent at the last run;
  recheck actuator and bench state before any new physical action.
