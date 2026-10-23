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

Hardware has **not** been reflashed or reset. The diagnostic task-witness image
app42d26756/sourcece68040 is still installed by the prior approved A/B restoration.
Returning source code to the product baseline does not restore a normal image.
Any later normal-profile flash needs its own exact image/preflight/authority.
Preserve untracked `hil/config/pulseview/20261020-uart-can-en-gpio25.pvs`.

## Product return point

Existing recording growth, Settings-bound size limits and bounded unrecorded
monitoring are already integrated; do not reimplement them. Use the
[backlog](../backlog.md) and [demo checkpoint](demo-delivery-checkpoint.md): finish
the usable monitor → record → Stop → reopen workflow and regress demonstrated
software blockers, without a visual redesign or another watchdog investigation.
Native/HIL walkthrough remains separately scoped, not a new run here.

After the demo, discuss/select the first small declarative rest-bus behavior and
panel bindings before their implementation; CAPL replacement language/editor
choices remain open. Physical CAN FD needs suitable hardware; initial LIN and
other providers stay separately scoped. They are not folded into this cleanup.

## Cleanup acceptance and integration

- Product code remains byte-identical to baseline; only handoff/backlog docs change.
- Diagnostic branch/raw artifacts and the user's PulseView file remain intact.
- Investigation is parked, not falsely resolved; no hardware mutation occurs.
- Validate docs/whitespace and commit this bounded closeout before a new feature.
  Push/merge are separate actions; no unrelated feature is stacked on this branch.

Older integrated product detail is in the
[archived baseline handoff](current-work-history-2026-10-24.md). Read historical
records only for a specific question, not as the active work queue.
