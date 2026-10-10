# Current work — resumption pointer

Updated: 2026-10-10. Inspect actual Git state before acting; this pointer is
neither a live hardware inventory nor permission to open/reset/flash a board.

## Integration and active work

Completed software outcome: **S2a connection ownership foundation**, branch
`codex/connection-ownership-foundation` from synchronized main `7c30894`,
[PR #10](https://github.com/floewald/cansim/pull/10). Tested code checkpoint
`f68d0c9`; only Markdown receipts follow. Verify PR integration and actual Git
state; if merged/synchronized, start a fresh S2 branch rather than recreating
the registry or appending workers to the completed branch.
[PR #9](https://github.com/floewald/cansim/pull/9) merged the reviewed S1 feed and
shared-session plan; its tree matched the verified branch exactly. Do not
rebuild S1. Follow the [S2a plan](connection-ownership-foundation.md) for
multi-resource reservations, unresolved-identity exclusion, stress cases and
recording size/rotation direction. Native H1/H2/recorder stay conservatively
exclusive; this component is not native multi-adapter support or shared duplex
intake. Next: integrate S2a, then [S2 workers](shared-live-session.md), S3/S4
guarded recording/native binding and L1 storage. No hardware permissions.
Resume focused test:
`cargo test --locked -p cansim-application --test connection_ownership_contract`.
Plan/code review PASS, no P1/P2. Six initial scaffold scenarios failed; eight
contract and two private metadata/poison checks PASS. `cargo xtask check` PASS
(138 Markdown files); affected desktop suite PASS (39 tests). Exact evidence
and non-claims belong in the selected plan. Checkpoint subject:
`Add bounded per-resource connection ownership`; integrate before S2 workers.

- [PR #1](https://github.com/floewald/cansim/pull/1) merged all accumulated work
  into `main` at `bbc80c5`; local `main` was synchronized. See the
  [integration verification](main-integration-2026-10-09.md).
- [PR #2](https://github.com/floewald/cansim/pull/2) merged the Git workflow into
  `main` at `9f5f4a0`; local main was synchronized. The
  [procedure](../engineering/git-workflow.md) owns future integration rules.
- [PR #3](https://github.com/floewald/cansim/pull/3) merged native fake-source
  recording controls into main at `3db7d40`; local main was synchronized with
  identical tested product content. See the
  [native controls plan](native-finite-recording-controls.md).
- [PR #4](https://github.com/floewald/cansim/pull/4) merged the
  [DevOps gates](devops-local-gates.md) at `7dda88e`; local main synchronized
  with identical tested content. Actions remain disabled; local gates work.
- [PR #5](https://github.com/floewald/cansim/pull/5) merged the
  [ordered H2 batch repair](h2-read-batch-evidence.md) at `ed79fd1`; local main
  synchronized with identical tested content. No hardware proof is implied.
- [PR #6](https://github.com/floewald/cansim/pull/6) merged the
  [source-failure boundary](recording-source-failure.md) at `0ed1608`;
  local main synchronized with the verified tree. No new hardware proof.
- [PR #7](https://github.com/floewald/cansim/pull/7) merged the
  [background owner](background-recording-owner.md) at `a1213d3`; synchronized
  main is the base for the current native binding. Do not rebuild that owner.
- Latest delivery: `codex/native-h1-recording-binding` from `a1213d3`,
  [PR #8](https://github.com/floewald/cansim/pull/8), tested code `6c41701`.
  [native H1 binding plan](native-h1-recording-binding.md). Receive-only adapter
  source, native background commands and shared H1/H2/recorder gateway lease.
  No frontend controls, shared live-history view or new hardware acceptance.
  Resume: `cargo test --locked -p cansim-desktop --offline h1_recordings`.
  Software complete: adapter 10 checks, desktop 39 checks, core/desktop gates
  and targeted review closure PASS. PR #8 is merged at `10de8b3`; local main
  synchronized before this planning branch. The shared-session return point
  above supersedes frontend-only controls; do not rebuild this
  binding, feed recording from UI polling or open a second reader for its chart.
  Actual OS thread-creation failure is state-modeled, not injected.
  Verified, agreed-scope merges now have the user's standing approval under the
  [Git procedure](../engineering/git-workflow.md); unresolved decisions wait.
  Product versions remain deferred.

## Product return point — R2/M2/H2d

Implemented foundations and native fake-source controls:

- [Finite Stop/health](finite-recording-controls.md),
  [persistent storage Settings](recording-storage-settings.md) and
  [finite recording workspace](finite-recording-workspace.md): owned handles,
  bound destinations, explicit finalization and immutable prefix/reopen.
- Shared chart [time](chart-time-navigation.md),
  [pointer](chart-pointer-navigation.md) and
  [stacked readability](chart-stacked-readability.md) checkpoints; completed
  [virtual latest-message table](latest-message-monitor.md).

Native worker ownership and fake-source UI Start/manual Advance/Stop/Finalize/
health/reopen are implemented using the setting bound at Start. Follow the
shared-session plan above before frontend-only recording work. Native-window
and separately authorized live ESP acceptance remain required;
**R2L/M2a long-running capture** is an explicit follow-on, not a finite-cap bump.
Persistent catalog/import and physical latest-message freshness need separate
contracts. Do not reimplement the completed recorder layers.

Start from the [backlog triage](../backlog.md#next-slice-triage--2026-10-09) and
[milestone roadmap](mvp-milestone-roadmap.md). Next focused application check:
`cargo test -p cansim-desktop --offline finite_recordings`.

## Historical hardware checkpoint

On 2026-10-10, the operator confirmed unchanged gateway `0001` / ECU `6`,
onboard termination and isolated wiring. A five-second receive-only CLI run at
`a1213d3` saved/reopened 60 Classic frames plus one capability at 500 kbit/s,
with zero reported diagnostic concerns. Full recording/run metadata remain
local under ignored `target/cansim/esp-stream-2026-10-10-baseline-01*`. This
proves the existing CLI path, not the new native/background binding, and is not
permission for a new hardware action.

Last hardware-evidence commit: `d8fa784`. The
[bounded fault bench](hil-fault-bench.md) passed two selected scenarios and
retained an original-byte regression. Both boards were restored to normal
receive-only/servo-disabled profiles; servo was absent. This is historical
evidence, not current wiring/role or physical-action permission.

## Still open / not implied

- H3b: historical startup/missing-first-reply cause; rejected raw ingress is
  needed for the next discriminating check.
- H2: mixed-valid/error read-batch evidence loss is repaired in software in PR #5.
  Native/HIL fault acceptance and durable error export
  remain unproved; the H1 fault-bench acceptance does not establish them.
- Native UI/HIL walkthrough, generic physical TX, servo motion, LIN and other
  adapters/protocols remain separate work. Recheck actuator and bench state
  before any new physical action.
- Chart toolbar/ribbon redesign, layered value axes and native gesture/load
  acceptance remain separate; do not infer these from component/browser checks.
