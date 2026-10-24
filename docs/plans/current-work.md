# Current work — product backlog resumed

Updated: 2026-10-24. Inspect Git before acting. No hardware action is authorized
by this pointer.

## User decision and current branch

The user stops active gateway investigation and requests cleanup/return to the
implementation backlog. Incident #86 remains unresolved; it is not a release
claim, fixed fault or blocker for all source-independent product development.
No further connection trials, FIFO/tick instrumentation or gateway rewrite.

Cleanup branch `codex/return-to-product-backlog` starts directly from synchronized
`main`/`origin/main` at `0ef2118`, not on top of diagnostic changes. The entire
investigation is preserved **unmerged** on
`codex/gateway-serial-opening-investigation`, tip `20932b5`. Keep that branch,
original ELFs/images and ignored raw evidence; no deletion, reset or cherry-pick
of its experimental tooling is part of this cleanup. No GitHub incident closure.

## Last hardware observation and installed state

The ten warm-reconnect trials passed:605frames, clean confirmed Stop, complete
paired byte evidence, no reported boot change or task-progress loss. Root cause,
cold-start and long-session reliability remain unproven. Original run/index:
`target/cansim/reconnect-campaign-20261024-jpoZNd/`.
Its full receipt remains in the parked branch at
`hil/fixtures/bounded-reconnect-2026-10-24.md`; do not regenerate it on this branch.

Hardware now has the [normal main guarded-v2 image](../../hil/fixtures/main-gateway-restoration-2026-10-24.md):
source0ef2118, app63f8d9c8. The user explicitly requests restoration and freshly
confirms untouched HIL. One gateway0001 flash verifies all three writes and
returns after the normal hard reset; ECU6 unchanged, both ports free. No
heartbeat/runtime markers/crash console remain in this image. Deployment only:
no extra handshake, CAN command or long-run acceptance. Exact image/ELF/manifest
and logs stay under `target/cansim/main-gateway-restore-20261024-ok1Xjj/`.
Preserve untracked `hil/config/pulseview/20261020-uart-can-en-gpio25.pvs`.

## Product return point

The requested [single normal-firmware ESP/analyser check](../../hil/fixtures/main-gateway-check-2026-10-24.md)
passes:60frames, Ready/clean confirmed Stop, no fault/omissions,50M clean samples,
5478read/112write bytes equal wire. Normal image unchanged, both ports free;
no retry/control/reset/reflash. Stop hardware trials; incident#86 stays unresolved.

The CAPL/panel discussion and three-role adversarial review now select Python
for definition/code generation, not runtime control or Python-to-native
translation. Rust remains the engine; future C/Rust models share its scheduling
boundary. The user asks to backlog the tracer bullets and begin implementation.
See **WT1–WT6** in the [backlog](../backlog.md) and the bounded
[Python-defined workspace tracer](python-defined-motor-workspace.md).

Next: integrate this closeout before new feature code, then WT1 generates,
validates and runs a saved virtual `motor-target-v1` workspace through real
native behavior. WT2 adds the small desktop panel; WT3 separately gates guarded
ESP/servo use. Drag-and-drop, VS Code/integrated editor support, general model
plugins and MATLAB integration stay later. A packaged demo/broad UI overhaul
is not a prerequisite. After a useful virtual workspace/panel, return to
continuous-recording acceptance (**M2a/R2L**), not a scripting-platform detour.

Growing recording, Settings-bound size limits and bounded unrecorded monitoring
are already integrated. Remaining continuous-recording work is user workflow,
bounded-memory/limit/failure/reopen and representative load/duration acceptance,
not rebuilding storage. Physical CAN FD needs suitable hardware; LIN and other
providers remain separately scoped. No new feature code on this cleanup branch.

## Cleanup acceptance and integration

- Product code remains byte-identical to baseline; only docs/receipts and the
  next bounded implementation plan change.
- Diagnostic branch/raw artifacts and the user's PulseView file remain intact.
- Investigation is parked, not falsely resolved; the separately approved
  restoration/check above authorize no further physical action.
- Validate docs/whitespace and commit this bounded closeout before a new feature.
  Push/merge are separate actions; no unrelated feature is stacked on this branch.

Older integrated product detail is in the
[archived baseline handoff](current-work-history-2026-10-24.md). Read historical
records only for a specific question, not as the active work queue.
