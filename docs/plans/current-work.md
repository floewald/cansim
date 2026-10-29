# Current work — compact working document

Updated: 2026-10-29. Inspect Git before acting; this is not hardware permission.

## Active software batch

PR125 merged at `3d00602`; `main` was synchronized. The user selected the
hardware-independent order ARXML → executable multi-ECU CAN → virtual LIN →
editors, while hardware/colleague feedback wait. The active independent branch
`codex/arxml-virtual-trace` starts at `3d00602`. Its
[deep-lane plan](arxml-virtual-trace.md) implements a bounded ARXML CAN profile
decoded against original virtual servo facts, with shared desktop/MCP access.
Draft [PR126](https://github.com/floewald/cansim/pull/126) contains the reviewed
software outcome and the preserved intermittent bridge investigation.
The owned example, focused tests, native walkthrough, frontend/native gates and
independent review are complete. The default core gate reported intermittent
local bridge read failures; isolated shared-tool tests passed 117 normal-thread
repeats before a different timeout-setup error, then 400 temporarily instrumented
repeats passed without capturing its cause. Both one-thread and normal-thread
full gates passed on repeat. The user selected investigation before merge. A
macOS nonblocking accepted-socket race was reproduced and a bounded repair plus
red-first test passed independent transport review. Further controlled loopback
experiments reproduced a plausible chain from that race to the recorded client
timeout-setup symptom; its historical OS error remains unknown. Safe diagnostics
and a real socket response regression are included; independent review and the
full core gate passed after that change. The next eligible slice after
integration is executable multi-ECU virtual CAN. No physical action or
gateway-worktree access is authorized.

The user chose a first colleague presentation on their Mac and approved parking
the unfinished computer-use accessibility investigation unless an easy fix is
supported by evidence. Its independent local branch is
`codex/virtual-workspace-ax-investigation` at `46e7bf2`, based on `18aeea3`;
its diagnostics are not merged. The user explicitly selected the demo guide
while that branch remains open, an exception to the default sequential workflow.
The independent `codex/mac-virtual-demo-entry` branch started from synchronized
`main` `18aeea3`, had no dependency on the parked branch, and merged as PR125.
Its [plan](mac-virtual-demo-entry.md) covers the source-run Mac presenter route,
guide corrections and AI/API verification. Reconcile the parked branch before
returning to it. No physical action is authorized.

PR117 merged at `6410666`; its [virtual servo entry](servo-demo-entry.md) passed
a native macOS walkthrough. PR119 merged at `2ef494d`: the [status-history slice](virtual-servo-status-history.md)
exposes bounded observations in the chart and inspector, with software gates
and independent review passed; its two-point native visual check now passes
as described in the plan, including save/reopen.
The user asks for subagent-assisted autonomous progress toward a CANoe-like
tool. Two bounded reviewers checked engineering workflows and architecture;
`codex/servo-roadmap-review` records an outcome sequence under existing backlog
anchors and updates stale automation status. PR120 merged at `3b4450c`.
The active goal is a colleague-reviewable software-only servo demo. PR122
merged at `679b3bd`, clarifying the [saved chart time origin](saved-chart-time-origin.md).
The [accessibility diagnosis](virtual-workspace-accessibility-diagnosis.md)
reproduces the omission and narrows a hypothesis, without finding its cause.
PR123 merged at `57511b3`. The user requested a cohesive outcome rather than
rapid small PRs: the [virtual servo journey](virtual-servo-journey.md) on
`codex/virtual-servo-journey` has focused, full frontend, native virtual and
independent-review evidence and merged as PR124 at `18aeea3`. Real-user and
screen-reader evidence remain open; preserve workspace ownership and run state.
No serial, hardware or actuator action is authorized; the gateway experiment
worktree stays untouched.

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
