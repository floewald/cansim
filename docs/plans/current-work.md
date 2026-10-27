# Current work — dockable workbench

Updated: 2026-10-27. Inspect Git before acting; this is not hardware permission.

## Integrated milestone

[PR107](https://github.com/floewald/cansim/pull/107) merged the software-only
Python workspace/panel, shared desktop/MCP and managed background recording
milestone at `55d8d00178c4fc4359d65686522499597d5d5324`.
Local main and origin/main match; merge tree equals verified PR head `2e9dbb7`.
Core786 tests, native107 tests/strict lint, reference frontend aggregate/build
and the final native virtual recording walkthrough pass. Exact evidence and
known timeout caveats are in the [recording plan](modern-mcp-and-managed-virtual-recording.md).
No incident closure, physical-servo acceptance or hardware action is implied.

## Next authorized direction

User selects dockable/source-aware views and UI improvement first, then a real
servo workspace demonstration. Branch `codex/dockable-workbench` starts directly
from synchronized main `55d8d00`. The first virtual docking implementation now
has focused layout/React/bootstrap/native-source evidence and a closed targeted
review. Final gates PASS:108 native tests/strict lint, reference frontend clean
install/build/full aggregate and283 Markdown files. Source is a local verified
checkpoint, not a second merged feature. Exact frozen-tree receipts are in the
[plan](dockable-workbench.md#final-changed-surface-gates--2026-10-27). Follow the
[bounded first-slice plan](dockable-workbench.md). Preserve one application
owner and explicit controls; no duplicate engine or reconnect-per-movement.
Review the changed view/source boundary once, not another broad fault review.

The fresh-source native walkthrough passed Move/resize/Restore, pinned child
source, Re-dock, OS-close recovery and replacement invalidation. It exposed
default-size chart placement and child horizontal clipping defects. Their
scoped frontend repair has focused RED→green evidence. Native geometry recheck
now PASSes: first chart lane visible in the default main window; full time axis
and markers visible in the detached window. The second lane/Raw trace still need
modest main-window scrolling. The renewed reference frontend install/build/full
aggregate PASSes; unchanged native/core receipts remain applicable. Native drag
is still unproven, with the native Move-controls alternative verified. See the
plan's rendering-repair section for screenshots and exact final receipt. This
is a local checkpoint, not a second merge or physical acceptance.

AI/API impact stays explicit. Layout gestures are presentation-only; simulation,
recording, evidence and permissions still use the same existing native/MCP
application operations. Do not hide new execution functionality behind GUI-only
controls. Later physical view/demo work needs its own current HIL preflight.

## Preserved state and limits

The owned native test app/server are closed. User changes to
`hil/docs/bench-plan.md`, `hil/docs/hardware-inventory.md` and the untracked
`hil/config/pulseview/20261020-uart-can-en-gpio25.pvs` remain untouched/uncommitted.
The Rust gateway experiment worktree is separate and was not merged.
Incident86 remains unresolved; do not resume experiments or open serial ports
from historical evidence. Servo demonstration is a later acceptance step.

Earlier evidence, installed-image history and diagnostic handoffs are retained
in the [archived handoff](current-work-history-2026-10-27.md); load only when relevant.
