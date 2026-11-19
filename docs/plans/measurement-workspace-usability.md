# Measurement workspace usability

Authorized 2026-10-26 on `codex/servo-workspace-demo`, base `0ef2118`, starting
checkpoint `e879147`. Related to the unmerged workspace-demo outcome; no push,
merge, firmware change or physical action is included.

## Outcome and boundaries

Operate should expose selected hardware, Start/Stop measurement and compact
evidence status above a chart/panel workspace. Hardware settings remain in
Hardware. Fresh physical declarations are collected in one contextual Start
review, not routine CAN configuration checkboxes. Powered-servo preflight stays
separate and complete. Start captures only; Arm/one target/Disarm remain explicit.
Development traffic recording and bounded serial diagnostics default on.

Stop coordinates capture Stop, source join and eligible file completion in the
native owner, not a React effect. It closes command admission first, never sends
Arm/target/hidden Disarm, retains independent Stop/Disarm/file receipts and does
not claim actuator stop. A bounded wait for capture completion precedes resource
release; deadline/failure is not confirmed Stop. Storage failure cannot erase the
source receipt. Existing individual operations remain in Diagnostics for recovery.

Use a compact toolbar and resizable regions, with details/recordings in separate
local views. Pane switching is passive and cannot replace the connection owner.
Full docking/detached windows remain required follow-ups, not this slice. No MCP
server, generic rest-bus sender, virtual scheduler or watchdog repair is included.

## Regression investigation

Original user paste (kept private outside the repository) contains 237 repeated
Saved recording inspector headings. Source has a chart and inspector using the
same sibling key. Test that hypothesis with actual React reconciliation; static
markup alone cannot prove DOM retention. A synthetic reproducer does not establish
every cause of the historical native symptom.

## Acceptance / evidence matrix

| Claim | Focused evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| One inspector/chart after repeated snapshots | Actual React reconciliation regression; component tests | Changed attempt resets each pane without stale inspection | Historical native reproduction |
| Start is discoverable without a checklist wall | Component Start review/defaults/request tests | Cancelled/stale review never opens; incomplete servo preflight refused | Operator acceptance on hardware |
| Chart and controls precede details | Composition/order and bounded/resizable layout checks; software visual check if available | Empty/faulted capture retains explicit status | Representative rendering load |
| One Stop coordinates the normal lifecycle | Native scripted-port/real-storage composition | Source/recording failure keeps independent results; no hidden control/retry | OS serial deadline and actuator behavior |
| View switching never changes ownership | Component/shell passive navigation tests | Late/stale replies cannot replace another attempt | Detached windows and physical navigation |

Use focused regressions during implementation, one targeted review for lifecycle
and permission preservation, then reference frontend install/build/aggregate,
affected native tests/lint and docs/whitespace checks. Preserve user HIL edits.

## Verification receipt — 2026-10-26

- The actual React reconciler left 301 inspector nodes after 300 passive snapshots
  against the old duplicate sibling keys. Distinct role/source keys retain one
  inspector/chart across 300 snapshots, attempt replacement and unmount. This
  regression now runs in `test:guarded-v2` and the frontend aggregate. A minimal
  host tree exercises reconciliation, not browser geometry.
- Component regressions cover empty/cancelled/duplicate/stale-replacement Start
  reviews, powered-servo restrictions, exact configured requests, always-on
  bounded development evidence, passive view/size changes and independent Stop
  uncertainty. A cancelled confirmation cannot approve a newer identical review.
  A test deadline prevents unresolved fake IPC promises from exiting green.
- Endpoint-picker tests check manual discovery only, readable names/exact copied
  paths, no auto-selection/open and refusal of an old selection after a failed
  refresh. Cancelling Start retains the configured channel selection.
- Native scripted-port/real-file composition checks normal/read-fault Stop,
  source release, independent audit/trace finish, actual source summaries on
  reopen, no hidden controls/repeated Stop, missing Stop replies and explicit
  optional trace-close prefixes. A skipped/failed trace writer is closed after
  source join, without falsely finalizing it. All 102 desktop tests and strict
  all-target desktop Clippy pass.
- Reference Node 24.21.0/npm 11.19.0 clean lockfile install, production build and
  full frontend aggregate pass. No dependency/lockfile or install-script approval
  change; the install reports zero known vulnerabilities.
- The isolated software preview builds the actual shell/components with only
  a replacement IPC module that refuses every physical mutation. At 1180x820,
  chart bounds were top 328.5/bottom 713.5 px: visible without document scrolling.
  Recordings shows one inspector, hides the live chart and restores it on return;
  browser console has no warnings/errors. This is synthetic DTO/browser evidence,
  not native Tauri or hardware acceptance. The preview tab/server were closed.
- One targeted reviewer passed lifecycle/permission preservation, with focused
  closure for optional-writer release, endpoint selection and stale confirmations.
  No P1/P2 finding remains. Documentation/whitespace checks pass.
- The extra `cargo xtask check` reached over20 minutes across unchanged core
  suites without a reported failure, then was deliberately interrupted (exit130)
  to avoid extending this UI/native slice indefinitely. It is **incomplete, not
  passed**. Final changed-surface gates are the full frontend aggregate/build,
  all102 native tests, strict native lint and documentation/whitespace checks.
  Core application/domain/transport/storage source was not changed.

## Handoff

No physical port was opened, flashed, armed or transmitted on. Current app/dev
server closure was confirmed by the user before source edits. User HIL document
and PulseView edits remain untouched. The new
[workflow guide](../user-guide/measurement-workspace.md) describes actual scope.

Next: native-window walkthrough of the implemented layout without opening a
device; restart the normal desktop development app when convenient. Commit only
this related verified slice locally; no push/merge. Native appearance and live
Start/Stop remain pending a separately
authorized bench run; preserve the parked gateway issue. Two seconds bounds the
capture-completion wait only, not a blocked OS I/O/storage join. Full docking,
window detachment, representative load/soak, continuous serial diagnostics and
MCP are not implemented by this slice.

## Proposed follow-up — one Run workspace across sources

2026-11-19. This follow-up concerns the current desktop Run shell. Today its
selector mixes where measurements come from (Virtual, Physical) with an
operation (Capture). In the C5 route the shell hides the docked working area,
substitutes a dedicated capture page and changes the command bar and footer.
An engineer who learned where to inspect a frame on one source has to learn
another layout on the next one.

**First workflow.** Open a configured bench, start a measurement, find one CAN
ID, inspect its original bytes, stop and reopen the recording. Repeat with the
same pane arrangement on the virtual source and on C5 receive-only. Include
one interrupted run in which the engineer identifies what was saved and what
recovery action is available.

| Order | Deliverable | Acceptance | Dependency |
| --- | --- | --- | --- |
| 1 | Two populated views of the same Run screen, one with a simulated source and one with gateway 7250. Show a fault variation. Compare a compact fixed command strip with a shallow task ribbon. | In a short walkthrough an engineer can point to the target, Start/Stop, trace, recording outcome and next fault action without coaching. Record the first hesitation. | Offline fixtures and one design review. |
| 2 | Put virtual and C5 measurement commands and status in the same shell. Show source, channel, rates and receive/control scope at the point of action. Keep the existing source owners and operator grants. | Start/Stop stay in the same place. The selected source receives exactly one intended command. Selecting or arranging a view never opens a port, grants access or sends a command. An active run stays bound to its original source. | Component and native fixture tests. |
| 3 | Present both sources in the same docked trace and frame inspector. Keep pane placement and column choices across sources. Clear selections and cursors when their recording or run changes. | A selected row shows the exact bytes, clock and origin from its own run. Unsupported signal decoding is explicit. Saved and live evidence stay distinguishable after release or failure. | Offline tests using recorded or synthetic fixtures. |
| 4 | Repeat the workflow on the isolated C5 bench. Then extend the shell to existing guarded physical control. Offer ticket linking from a recording or test result and retain a discoverable entry for standalone ticket work. | An operator finds the frame and reopens the saved evidence. Control actions appear for a capable reviewed target and keep their existing authority checks. Ticket lookup stays optional throughout measurement. | C5 bench for live acceptance. Separate compatible control bench for live TX verification. |

Use the existing [measurement policy](../architecture/measurement-run-policy.md)
and [workbench design practice](../engineering/workbench-design.md). The source
answers where the data comes from. The measurement policy answers which actions
are allowed. Recording has its own state and outcome. Preserve each available
backend's storage and Stop semantics while bringing their presentation together.
Verified grant/attempt identity and MCP operations continue to belong to the
shared owners. Keep the current HIL investigation independent of the design
review. These steps are proposed work, with no runtime or hardware change here.

### Retrospective on the split Run view

PR179 exposed C5 receive and its existing session owner in the default
workbench. Its acceptance focused on correct target, authority, fault visibility
and passive navigation. PR182 compacted controls within that route. Both are
valuable engineering outcomes. The route tests also explicitly check for
different menus and absent controls when entering C5 capture. They can all
pass while an engineer loses the trace layout they just learned.

The clearest user observation came during fault recovery. The operator released
a saved receipt and still needed directions to find fault review and enable.
The old footer also reported an unsaved archive after release. Explaining each
step and adding disclosures helped document the implementation, but left the
operator to reconstruct the sequence. The footer and recovery controls were
corrected in November. Their repair leaves the cross-source navigation question
open.

For the concept review, give the same engineer the same frame-finding task on
two sources in succession. Before giving hints, record their first action on
the second source, any controls they search for again, and whether they can say
what was saved after a fault. The designer owns the walkthrough and revisions.
The operator supplies the task and shows where they hesitate. Carry forward
session ownership and evidence regressions when implementing the chosen shell.
