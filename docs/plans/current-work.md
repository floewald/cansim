# Current work — compact working document

Updated: 2026-10-29. Inspect Git before acting; this is not hardware permission.

## Active software batch

PR117 merged at `6410666`. The [virtual servo entry](servo-demo-entry.md) now
opens the Python-defined panel directly from Bench; software gates, independent
review and the native macOS virtual walkthrough pass. The user selected a
presentable servo demo first, then CAN FD hardware and, as available, the
colleague's ECU/ARXML/LIN workflow. PR118 recorded the native result and UI
observations. The next bounded slice is [virtual servo status history](virtual-servo-status-history.md)
on `codex/virtual-servo-status-history` from synchronized main: existing bounded
observed statuses now reach the native chart and inspector. Software gates and
independent review pass; integrate, then visually check two points when the Mac
is available. The accessibility tree omission after workspace changes needs
separate diagnosis.
HIL, LIN execution,
physical authority and the separate gateway experiment remain outside this
software outcome. No serial, hardware or actuator action is authorized.

## Previous recording slice

`codex/virtual-recording-catalog` starts from synchronized main `d4b88b0`
(PR111 merged). The user selected a restart-discoverable virtual recording
catalog in Analysis, with shared AI/API access and clear workspace separation.
The [slice plan](virtual-recording-catalog.md) records scope, acceptance and
evidence. The native example reached Save and, after restart, Analysis reopened
nine finalized facts without a workspace; no hardware access. Core, native and
reference frontend gates pass. The final frontend-only race fix has its own
regression and fresh frontend gate; Rust evidence is unchanged. The verified
local slice was reviewed independently at the user's request. Two review
findings were repaired with red-first regressions and the reviewer passed
closure. The user authorized push/PR/merge after review. Core, native and
reference frontend gates for the repair pass; the test-only root-collision
follow-up is covered by the final core gate. PR112 is merged as noted above.
Do not touch the separate Rust experiment worktree.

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

## UI integration and handoff

PR110 merged at `96e1ac5`; main was fetched and matched origin before starting
independent branch `codex/linked-workbench-focus`. The user found checkpoint
`bb8f95e` insufficient: controls still feel embedded in the working area.
The user approved the software-only UI checkpoint and explicitly requested its
PR and merge. The [implementation plan](linked-workbench-implementation.md)
records the fixture, frontend and earlier native evidence, and the revised
layout's still-pending native check. Inspect Git/PR state rather than assuming
integration occurred. This is software-only and grants no hardware permission.

The user corrected and approved the workspace responsibilities. Bench now
shows a read-only fixed virtual topology and setup, Operate holds the virtual
panel/chart/trace, and Analysis holds its saved-recording reader. Duplicate
browser navigation is removed. The [native virtual walkthrough](servo-demo-entry.md#native-virtual-walkthrough--2026-10-29)
now covers this arrangement for the bundled servo demo. Topology editing,
physical topology, other protocols and broader accessibility/platform coverage
remain open. Preserve AI access, active session ownership and status visibility.

After UI integration, the user intends to resume the separate embedded
investigation in another session. Its worktree and checkpoint below remain
intentionally unmerged. Do not merge main into that worktree or perform physical
work without an appropriate new instruction and the current HIL preflight.

## Preserved state and limits

User changes to
`hil/docs/bench-plan.md`, `hil/docs/hardware-inventory.md` and the untracked
`hil/config/pulseview/20261020-uart-can-en-gpio25.pvs` remain untouched/uncommitted.
The Rust gateway experiment worktree is separate and was not merged.
Incident86 remains unresolved; do not resume experiments or open serial ports
from historical evidence. The physical servo demonstration is a later acceptance step.

Earlier evidence, installed-image history and diagnostic handoffs are retained
in the [archived handoff](current-work-history-2026-10-27.md); load only when relevant.
