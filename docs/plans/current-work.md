# Current work — servo workspace demo branch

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

The user now asks to keep implementation unmerged until it is running in a
demo-ready shape, with a servo demonstration as the goal. Active branch:
`codex/servo-workspace-demo`, carrying local docs checkpoint `ca03b7a` on base
`0ef2118`; fetched origin/main still equals that base. This is one expanded
workspace-demo outcome, not a stack of feature PRs. Old closeout/diagnostic
pointers remain intact. No publish/merge to main or hardware permission is
inferred. The previous request to integrate the closeout first is superseded.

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

WT1 now implements generation, native validation and finite virtual execution
of `motor-target-v1`. Focused checks pass:4 application,4 CLI,16 fixture tests;
the actual Python20 ms example yields five raw-linked statuses in100 ms. The
targeted reviewer closed the pre-open file-type finding with a red/green local
FIFO test. Full core receipt `target/cansim/validation/1792856249780645000-45812-0/`
was deliberately interrupted during broad tests after successful fmt/Clippy;
it is failed/incomplete, not passing merge evidence. Full gates remain due at
the expanded demo boundary. See plan for exact evidence/non-claims.

Next implement WT2 on this branch: the application-owned interactive virtual
session and small desktop panel. WT3 separately gates guarded
ESP/servo use. Drag-and-drop, VS Code/integrated editor support, general model
plugins and MATLAB integration stay later. A packaged demo/broad UI overhaul
is not a prerequisite. After a useful virtual workspace/panel, return to
continuous-recording acceptance (**M2a/R2L**), not a scripting-platform detour.

Growing recording, Settings-bound size limits and bounded unrecorded monitoring
are already integrated. Remaining continuous-recording work is user workflow,
bounded-memory/limit/failure/reopen and representative load/duration acceptance,
not rebuilding storage. Physical CAN FD needs suitable hardware; LIN and other
providers remain separately scoped. WT1 uses no hardware; WT2 panel and WT3
guarded ESP/servo acceptance remain pending.

## Local checkpoints and integration

- The carried closeout was docs/receipts only. Feature changes now belong to
  the single workspace-demo outcome with focused tests and local commits.
- Diagnostic branch/raw artifacts and the user's PulseView file remain intact.
- Investigation is parked, not falsely resolved; the separately approved
  restoration/check above authorize no further physical action.
- Keep related checkpoints on this branch until demo readiness or a real decision/HIL gate;
  no automatic push/main merge after a technical tracer. Do not add unrelated
  backlog work, editor platforms or diagnostic experiments.

Older integrated product detail is in the
[archived baseline handoff](current-work-history-2026-10-24.md). Read historical
records only for a specific question, not as the active work queue.
