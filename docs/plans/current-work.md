# Current work — compact working document

Updated: 2026-10-28. Inspect Git before acting; this is not hardware permission.

## Integrated milestone

[PR107](https://github.com/floewald/cansim/pull/107) merged the software-only
Python workspace/panel, shared desktop/MCP and managed background recording
milestone at `55d8d00178c4fc4359d65686522499597d5d5324`.
Local main and origin/main match; merge tree equals verified PR head `2e9dbb7`.
Core786 tests, native107 tests/strict lint, reference frontend aggregate/build
and the final native virtual recording walkthrough pass. Exact evidence and
known timeout caveats are in the [recording plan](modern-mcp-and-managed-virtual-recording.md).
No incident closure, physical-servo acceptance or hardware action is implied.

The virtual docking foundation is now merged as
[PR108](https://github.com/floewald/cansim/pull/108), merge
`d1d8af7e401c25eec9da3927b37134a3a5c85545`. Merge tree equals verified head
`e168941`; main was synchronized before branching. No branch deletion or
hardware action. Its final receipts and native limitations are in the
[docking plan](dockable-workbench.md#native-walkthrough-and-rendering-repair).

The beginner exercise/hints are merged in
[PR109](https://github.com/floewald/cansim/pull/109), merge `2cfd83f`, equal-tree
to verified head94a8a63. Its [plan](beginner-engineering-workflow.md) records
frontend/docs/native acceptance and nine finalized original facts. No HIL claim.

## Current authorized outcome

PR110 merged at `96e1ac5`; main was fetched and matched origin before starting
independent branch `codex/linked-workbench-focus`. The user found checkpoint
`bb8f95e` insufficient: controls still feel embedded in the working area.
User accepted the [workbench design concept](workbench-design-concept.md) and
authorized production implementation. Follow the [virtual command-area slice](linked-workbench-implementation.md):
persistent virtual controls, setup browser and light/dark appearance. The Rust gateway
experiment remains intentionally unmerged and separate. Inspect Git and the
plan receipt before resuming. The software checkpoint and browser fixtures pass;
the native virtual run was walked through after manual Mac unlock. User feedback
adds a right-side legend with selectable color-matched names, square checkboxes
and last-loaded signal details; the remaining concept-to-production differences
stay open. The branch now also has focused view buttons, workspace navigation,
a selected-frame inspector and clearer expansion controls; inspect the plan for
fixture and native evidence. The virtual chart now overlays its compatible
signals; reviewing the implementation against the proposal remains open, as
does reopening the saved recording in the native reader. This is
software-only and grants no hardware permission.

The user corrected and approved the workspace responsibilities. Bench now
shows a read-only fixed virtual topology and setup, Operate holds the virtual
panel/chart/trace, and Analysis holds its saved-recording reader. Duplicate
browser navigation is removed. See the [separation checkpoint](linked-workbench-implementation.md#bench-setup-and-virtual-operation-separation)
for tests and limits. Native review of this new arrangement, topology editing,
physical topology and other protocols remain open. Preserve AI access, active
session ownership and status visibility while continuing this work.

## Preserved state and limits

User changes to
`hil/docs/bench-plan.md`, `hil/docs/hardware-inventory.md` and the untracked
`hil/config/pulseview/20261020-uart-can-en-gpio25.pvs` remain untouched/uncommitted.
The Rust gateway experiment worktree is separate and was not merged.
Incident86 remains unresolved; do not resume experiments or open serial ports
from historical evidence. Servo demonstration is a later acceptance step.

Earlier evidence, installed-image history and diagnostic handoffs are retained
in the [archived handoff](current-work-history-2026-10-27.md); load only when relevant.
