# Current work — resumption pointer

Updated: 2026-10-09. Inspect actual Git state before acting; this pointer is
neither a live hardware inventory nor permission to open/reset/flash a board.

## Integration and active work

- [PR #1](https://github.com/floewald/cansim/pull/1) merged all accumulated work
  into `main` at `bbc80c5`; local `main` was synchronized. See the
  [integration verification](main-integration-2026-10-09.md).
- Active docs-only checkpoint: `codex/git-integration-workflow` from `bbc80c5`.
  [Plan](git-workflow-checkpoint.md) and
  [procedure](../engineering/git-workflow.md) define scope, merge readiness,
  approval and synchronization. Approval for PR #1 does not authorize this or
  future PRs. Product versions are deferred (backlog F6c).
- Next safe action: inspect Git/PR state, finish/integrate this workflow outcome
  with approval, then branch from synchronized `main` for the product slice.
  Do not append product code to this workflow branch.

## Product return point — R2/M2/H2d

Implemented lower layers, not native recording controls:

- [Finite Stop/health](finite-recording-controls.md),
  [persistent storage Settings](recording-storage-settings.md) and
  [finite recording workspace](finite-recording-workspace.md): owned handles,
  bound destinations, explicit finalization and immutable prefix/reopen.
- Shared chart [time](chart-time-navigation.md),
  [pointer](chart-pointer-navigation.md) and
  [stacked readability](chart-stacked-readability.md) checkpoints; completed
  [virtual latest-message table](latest-message-monitor.md).

Next product outcome: plan native worker/command ownership and fake-source UI
Start/Stop/health/reopen using the setting bound at Start. Follow with separately
authorized live ESP recording acceptance, then **R2L/M2a long-running capture**.
Persistent catalog/import and physical latest-message freshness need separate
contracts. Do not reimplement the completed recorder layers.

Start from the [backlog triage](../backlog.md#next-slice-triage--2026-10-09) and
[milestone roadmap](mvp-milestone-roadmap.md). Next focused application check:
`cargo test -p cansim-application --test finite_recording_workspace_contract`.

## Historical hardware checkpoint

Last hardware-evidence commit: `d8fa784`. The
[bounded fault bench](hil-fault-bench.md) passed two selected scenarios and
retained an original-byte regression. Both boards were restored to normal
receive-only/servo-disabled profiles; servo was absent. This is historical
evidence, not current wiring/role or physical-action permission.

## Still open / not implied

- H3b: historical startup/missing-first-reply cause; rejected raw ingress is
  needed for the next discriminating check.
- H2: mixed-valid/error serial read-batch evidence loss; not repaired by the
  H1 fault-bench acceptance.
- Native UI/HIL walkthrough, generic physical TX, servo motion, LIN and other
  adapters/protocols remain separate work. Recheck actuator and bench state
  before any new physical action.
- Chart toolbar/ribbon redesign, layered value axes and native gesture/load
  acceptance remain separate; do not infer these from component/browser checks.
