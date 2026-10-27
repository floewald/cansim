# Dockable workbench — first source-aware slice

## Direction and base

User authorizes software milestone PR107 integration, then dockable/UI work,
then a real servo workspace demonstration. Start `codex/dockable-workbench`
from synchronized main `55d8d00`, not the old unmerged demo branch. This plan
prepares the first bounded implementation; no runtime change or new hardware
permission is implied by the planning checkpoint.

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
| Child→existing native snapshot | Same run/revision/raw references; source replacement becomes unavailable/historical rather than following a new run. |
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
