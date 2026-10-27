# Dockable workbench — first source-aware slice

## Direction and base

User authorizes software milestone PR107 integration, then dockable/UI work,
then a real servo workspace demonstration. Start `codex/dockable-workbench`
from synchronized main `55d8d00`, not the old unmerged demo branch. The initial
planning checkpoint is followed by the software-verified first implementation
below; native visual acceptance remains pending. No new hardware permission.

Integration receipt: [PR107](https://github.com/floewald/cansim/pull/107) merged
at `55d8d00178c4fc4359d65686522499597d5d5324`; local main and origin/main match.
Its merge tree equals verified head `2e9dbb7`. Three operator-local HIL files
were byte-for-byte preserved through a clean temporary main synchronization;
no stash, branch deletion or hardware action. This branch is not stacked on
unmerged work. Historical handoff was archived to keep the active pointer small.

Follow W2a and the accepted [window-shell direction](workbench-window-shell.md):
panels, graphics and raw trace coexist rather than competing exclusive tabs.
Keep the [measurement workflow](measurement-workspace-usability.md) and
[AI/API impact check](../engineering/harness.md#aiapi-impact-check).

## First useful outcome

- Arrange and resize the virtual workspace's panel/readouts, graphics and raw
  trace in a compact main document, with clear pane titles and source identity.
- Provide drag docking plus a keyboard/menu alternative and Restore layout.
  Keep stable pane/component identity; moving a pane must not restart its owner
  or discard another pane's selected recording/job state.
- Detach virtual graphics into one native window pinned to the selected
  application instance/run. Re-dock/close changes presentation only. No second
  engine, hidden Start/Stop, automatic Advance, Save or resource connection.
- Keep host lifecycle and progress/error state discoverable above the document;
  move lengthy explanations/provenance into deliberate details, not a scroll
  wall ahead of the chart. Do not hide active uncertainty or fault state.
- Retain only bounded layout preferences, not credentials, run tokens or
  recording facts. Invalid/old preferences fall back to the default layout.

Use existing React/Tauri/chart pieces. Introduce no general docking/plugin
platform merely to host three panes. First native detachment is virtual-only;
guarded physical views follow only with their ownership/preflight preserved.

## Source and lifetime rules

The existing application facade remains the sole simulation/recording owner.
Child graphics uses bounded passive snapshots and exact instance/session
identity. Run replacement or app restart must visibly invalidate that source,
not silently retarget the child or invent continuity. Closing a child never
means Stop, Disarm, Save or actuator-stop proof. Native routes/window labels
and view kinds are host-validated, not arbitrary client-selected URLs/files.

The detached entry must bypass the main `App` tree entirely: its legacy
startup effect invokes `run_motor_preset`. Test child open and reload through
the actual bootstrap with only passive source reads, never a preset/control
call. Scope required Tauri capability permissions to the fixed child label;
do not widen the main capability to arbitrary windows. Delayed old-source
replies must not repaint a replaced/unmounted child or restore live state after
source invalidation; validate identity and view generation at consumption.

This is sampled presentation, not instantaneous replacement detection. Every
successful child read is labelled last-settled evidence from its fixed source,
never current/live freshness proof. Replacement can occur between a native read
and delivery; a delayed successful reply may still show that explicitly labelled
old-source evidence until the next validity read rejects. After observed
invalidation or unmount, no late reply may restore it. The parent's detached
descriptor must include source identity: an old child's existence must not hide
the new run's inline graph or imply the old window follows that run.

Layout restore never opens hardware or starts a run. Do not put physical
preflight/authority inside a movable user-defined panel. Keep raw references,
clock labels and display omission counts intact across layout changes.

## AI/API impact

Pane gestures/geometry are presentation-only under the harness exemption, not
new execution capabilities. Native and MCP keep the same application run,
recording jobs and original facts; detachment must not fork the AI session.
If implementation adds source-selection or nonvisual workspace operations,
deliver their shared structured service/API in the same slice rather than
deferring them behind a GUI. No physical MCP capability is added.

## Test-first acceptance and gate

| Boundary | Required evidence / nearest wrong case |
| --- | --- |
| Layout model→real renderer | Valid drag/menu moves and resize; malformed/unknown panes/preferences refuse or reset without data/command effects. |
| Pane movement→lifetime | Real React reconciliation keeps one pane/inspector and stable owner after movement, repeated snapshots and layout restore. |
| Native open→shared source | Real host-selected virtual source/window descriptor; stale/foreign identities, duplicate windows and unsupported routes bounded/refused. |
| Child→existing native snapshot | Same run/revision/raw references; source replacement becomes unavailable/historical rather than following a new run; delayed old replies cannot repaint after invalidation/replacement. |
| Child bootstrap→application | Open/reload takes only the fixed passive graphics entry, never mounts App or invokes its preset/startup effects; least required capability is child-label scoped. |
| Close/re-dock→engine | No engine control, recording finish, hardware open or owner replacement; closing and reopening the view preserves the run. |
| Human/AI operation | Existing UI/MCP composition still sees the same owner and no time change from passive view work. |

One targeted Terra review owns pane lifetime/source identity; escalate only for
a concrete unresolved risk. Focused layout/component/native regressions first,
then reference frontend install/build/aggregate, affected native tests/strict
lint, Markdown/diff and a native two-window walkthrough. Reuse unchanged core
evidence unless implementation changes application/domain/transport/storage
behavior; then run the corresponding required core gate. No HIL required or
claimed by this presentation slice. A compile is not window/rendering proof.

## Following steps / non-goals

After the view tracer works, extend the same shell to the existing guarded
measurement panes without moving authority into presentation. Then create the
Python-defined servo workspace/panel example and perform its separately scoped
physical demonstration with fresh actuator/wiring/port confirmation. Maintain a
virtual fallback clearly labelled as such; do not call it servo acceptance.

No panel drag-and-drop authoring editor, VS Code extension, ARXML/Vector SDK,
CAN FD hardware, replay engine, gateway rewrite or watchdog diagnosis here.

## Focused implementation receipt

The first layout contract was RED on a missing model, then green with strict
version/order/size validation and an input cap of2048 UTF-16 code units before
JSON parsing. Three stable panes use preferred widths200–1200px and CSS order;
real React movement/drag/Restore tests retain the saved reader and controller.
Cancelled drag followed by an external drop cannot move a stale pane.

Native fixed-label graphics reserves duplicate creation without holding its
registry mutex through window construction. A host-selected instance/session/
token pins passive reads. The main view uses the full detached descriptor, not
a Boolean: a new run remains visible inline while an older child stays pinned.
Existing core/application/transport/storage code is unchanged.

The single named pane-lifetime/source review found the main-entry startup-effect
risk. Its bounded closure PASSes: real child bootstrap/open/reload bypass App,
malformed queries fail closed without IPC, child capability grants no extra core
permissions, deferred replies retain explicit last-settled provenance, and
observed invalidation/unmount cannot restore another source. No zero-latency
replacement or live-freshness guarantee is claimed. Native source/foreign/run-
replacement and duplicate/open-failure reservation tests pass. Focused virtual
workspace, saved-reader, shell and latest-message composition plus build pass.

Final acceptance uses reference frontend and native gates plus docs/diff. Do not
repeat the unchanged whole-core suite solely for view code; PR107's core evidence
remains applicable to unchanged application/domain source. A native two-window
walkthrough was attempted but the Mac had locked before UI interaction. The
owned development process was closed; no hardware, serial or AI grants touched.
Window rendering/OS-close/re-dock acceptance remains pending unlock, not passed.

## Final changed-surface gates — 2026-10-27

- Native PASS: `target/cansim/validation/1793120298545527000-26026-0/receipt.tsv`,
 108 tests and strict all-target Clippy. Source unchanged during the gate.
- Reference frontend PASS: `target/cansim/validation/1793120306424024000-26066-0/receipt.tsv`,
 clean install, TypeScript/Vite build and full regression aggregate. Source
 unchanged during the gate.
- Formatting/diff and283-file Markdown checks PASS. These receipt-only docs
 receive the final Markdown/diff check; no unchanged runtime-suite repetition.
- No application/domain/transport/storage source changed; reuse PR107's passing
 core evidence. This does not establish native rendering, real-time behavior,
 multi-monitor geometry, physical pane detachment or servo operation.

Checkpoint locally only. Resume after Mac unlock with the actual fresh two-
window flow, default-size visibility, movement/resize/Restore, child source,
re-dock, OS-close and replacement behavior. If source changes during a needed
UI repair, rerun its affected evidence. No second PR/merge or HIL action is
claimed by these automated gates. The three user HIL file hashes remain equal
to the pre-integration values; owned app/server are closed.
