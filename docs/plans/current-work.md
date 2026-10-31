# Current work — compact working document

Updated: 2026-10-30. Inspect Git before acting; this is not hardware permission.

## Active software batch

The user now prioritizes a convincing, intuitive servo demo and a searchable
matrix explorer, with physical movement as a later separately authorized
outcome and CAN FD/LIN after colleague approval. [PR130](https://github.com/floewald/cansim/pull/130)
merged at `d09864a`; the [plan](servo-matrix-explorer.md) records its review
and software gates. Native visual review is pending while the Mac is locked.
The next branch `codex/servo-matrix-named-values` starts at synchronized main
`d09864a`; its [plan](servo-matrix-named-values.md) extends the supported profile
with searchable named raw values and an owned servo example. Independent review
and core/native/frontend gates passed at `efa08db`; [PR131](https://github.com/floewald/cansim/pull/131)
merged at `cbc1cf6`. [PR132](https://github.com/floewald/cansim/pull/132)
merged at `49305ed` and provides the user's requested
[test walkthrough](../user-guide/servo-demo-user-test.md). The next branch
`codex/virtual-trace-named-values` starts at `49305ed`; its
[plan](virtual-trace-named-values.md) connects known matrix labels to virtual
trace values. Independent review and full core/native/frontend gates passed at
`417bcd0`; [PR133](https://github.com/floewald/cansim/pull/133) merged at
`0659294`. The user asked for another useful software improvement; branch
`codex/virtual-trace-id-filter` starts at that synchronized main. Its
[plan](virtual-trace-id-filter.md) adds a bounded passive raw-trace filter.
Independent review and the full frontend gate passed at `c803dd4`;
[PR134](https://github.com/floewald/cansim/pull/134) merged at `d6bd43a`.
The user approved continuing toward richer matrix information, a configurable
virtual rest bus, virtual CAN FD and a combined CAN/LIN example. The active
branch `codex/arxml-matrix-scaling` starts at synchronized `d6bd43a`; its
[plan](arxml-matrix-scaling.md) selects bounded units/scaling first. Independent
review and core/native/frontend gates passed on `4087a97`; [PR135](https://github.com/floewald/cansim/pull/135)
merged at `3d15ca8`. The next branch `codex/configurable-virtual-motor-project`
starts at synchronized main. Its [plan](configurable-virtual-motor-project.md)
adds explicit saved bindings and isolated execution on existing virtual CAN.
Independent review and core/native/frontend gates passed at `74c30e8` (native
and frontend at `eec79cd`, followed only by a format-only change). [PR136](https://github.com/floewald/cansim/pull/136)
merged at `7294778`. The active branch `codex/virtual-fd-arxml-trace` starts
from synchronized main and its [plan](virtual-fd-arxml-trace.md) connects an
owned 16-byte FD example to bounded ARXML interpretation. Independent review
and core/native/frontend gates passed at `fbb9e61`; [PR137](https://github.com/floewald/cansim/pull/137)
merged at `44a9694`. The active branch `codex/virtual-can-lin-timeline` starts
from synchronized main; its [plan](virtual-can-lin-timeline.md) coordinates
CAN and LIN on one bounded virtual timeline. Independent review and
core/native/frontend gates passed at `c02d8b8`; [PR138](https://github.com/floewald/cansim/pull/138)
merged at `6aaa883`. Active branch `codex/virtual-arxml-signal-watch` starts
from synchronized main; its [plan](virtual-arxml-signal-watch.md) connects a
passive signal watch to the selected run definition and trace. Independent
review and core/native/frontend gates passed at `de50d53`; [PR139](https://github.com/floewald/cansim/pull/139)
merged at `c40b457`. Active branch `codex/servo-demo-bench-hierarchy` starts
from synchronized main; its [plan](servo-demo-bench-hierarchy.md) improves the
servo-first presentation while preserving state and authority. Independent
review, synthetic browser rendering, and the frontend gate passed at `8fe354f`;
[PR140](https://github.com/floewald/cansim/pull/140) merged at `5643b8b`.
The user is reviewing UI over the weekend. Active branch
`codex/python-authoring-editor-support` starts at synchronized main; its
[plan](python-authoring-editor-support.md) covers static authoring help and a
separate debug/editor roadmap. Native UI review and user feedback remain pending. No physical action or gateway-worktree
access is authorized.

The Python editor-support and debugger-direction slice [PR141](https://github.com/floewald/cansim/pull/141)
merged at `85994b1`. Branch `codex/vscode-workspace-validation` starts at that
synchronized main; its [plan](vscode-workspace-validation.md) tests a deliberate
saved virtual-workspace validation command as an optional VS Code companion.
No debugger connection or physical action is authorized.

[PR142](https://github.com/floewald/cansim/pull/142) merged at `b1d4f48`; the
user prefers the VS Code companion now over building a full editor. The current
docs-only branch `codex/ecu-record-and-replay-direction` records the later
[long-running ECU evidence and replay direction](ecu-record-and-replay-direction.md).
UI review and fresh permission for any physical debugging remain pending.

The user selected the hardware-independent order ARXML → executable multi-ECU
CAN → virtual LIN → editors, while hardware/colleague feedback wait.
[PR126](https://github.com/floewald/cansim/pull/126) merged at `ac1a985`, and
main was synchronized. Its [plan](arxml-virtual-trace.md) records the bounded
ARXML profile, review, gates and bridge investigation. A reproduced macOS
accepted-socket race has a red-first regression and reviewed fix; controlled
experiments reproduce a plausible client-error chain but the original error's
OS code was not captured, so its exact cause remains unknown.

[PR127](https://github.com/floewald/cansim/pull/127) merged at `1f25910` and
main was synchronized. Its [deep-lane plan](virtual-multiecu-servo.md) delivers a bounded
shared-clock virtual example using real servo behaviors on separate CAN
networks, with desktop and API access. Independent review, focused tests, a
native walkthrough and all relevant gates pass; the plan records two earlier
core failures and their verified test repairs. [PR128](https://github.com/floewald/cansim/pull/128)
merged at `97472d8`; its [plan](virtual-lin-tracer.md) records the bounded
standalone LIN schedule, review, gates and guarded-test diagnosis. A separate
Mac review build exists but native visual inspection is pending because the
desktop locked.

[PR129](https://github.com/floewald/cansim/pull/129) merged at `a1527ae`.
Its [plan](servo-panel-authoring.md) selects a bounded saved servo-panel
template with shared API access. The user approved protecting a stopped unsaved
run and providing explicit discard, including for failed attempts. Shared-owner,
desktop and MCP implementation, independent review and full core/native/frontend
gates pass at code commit `8bf15c0`. Native Mac visual
inspection remains pending because the screen was locked. No physical action or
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
