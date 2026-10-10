# Current work — resumption pointer

Updated: 2026-10-10. Inspect actual Git state before acting; this pointer is
neither a live hardware inventory nor permission to open/reset/flash a board.

## Integration and active work

Active software outcome: **S2 ESP H2 duplex binding**, branch
`codex/esp-h2-duplex-binding` from synchronized main `2ae11b7` after merged
[PR #12](https://github.com/floewald/cansim/pull/12). Follow the
[binding plan](esp-h2-duplex-binding.md): existing encoded H2 transport to
the background worker, capability-only retries and a bounded opt-in terminal
bench. Five encoded-stream tests and four example guards pass; review closure is PASS.
Review caught Disarmed enum after uncertain Arm write admitting quit; red-first
regression reproduced it and the shared close predicate now checks fault and
dispatch uncertainty too. Final `cargo xtask check` PASS (142 Markdown files);
integration pending: [PR #13](https://github.com/floewald/cansim/pull/13).
Tested code `5ea3d2a584eac0a0a751b7e7b8c5e3433bc38ed2`; subsequent receipts
are Markdown only. Help smoke and diff check PASS. Desktop and firmware
unchanged; neither was revalidated. Ready under standing merge policy; inspect
actual PR/Git state, merge exact verified head, then synchronize main.
Resume: `cargo test --locked -p cansim-esp32-serial --test duplex_contract` and
`cargo test --locked -p cansim-esp32-serial --example h2-duplex-bench`.
Next acceptance: [early HIL receive, then guarded target](../../hil/docs/h2-duplex-verification.md),
with fresh operator role/port/wiring/servo-disconnected/ownership confirmation.
No boards opened or firmware changed. HIL is pending, not inferred from tests.
After that: S3 shared recording, S4 native migration, L1 long storage and L2 soak.
Integrate this software outcome before unrelated work; no native UI, persistent
audit, indefinite recording or generic TX is delivered by the terminal example.

Previous outcome: [background duplex component](background-duplex-owner.md),
[PR #12](https://github.com/floewald/cansim/pull/12), merged at `2ae11b7`.
Core gate (140 Markdown files), desktop 39 and review closure passed;
tested code `486fc04`. Do not rebuild the worker, S1 feed or S2a reservations.
Native H1/H2/recorder remain conservatively exclusive; recording limits apply.

- [PR #9](https://github.com/floewald/cansim/pull/9) integrated S1 and the
  shared-session plan at `7c30894`.
- [PR #10](https://github.com/floewald/cansim/pull/10) integrated S2a connection
  ownership at `2d0ee65`, tested code `f68d0c9` with docs receipt `4d310bb`.
  Registry, conservative native wrapper, stress/rotation direction are done;
  trusted identity resolution and native multi-adapter maps are not.
- [PR #11](https://github.com/floewald/cansim/pull/11) integrated S2b incremental
  H2 state at `d641f507`, tested code `37ed5b2` with Markdown receipts;
  core gate, desktop 39, H2 18 and private counter checks passed.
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
