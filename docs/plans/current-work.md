# Current work — resumption pointer

Updated: 2026-10-10. Inspect actual Git state before acting; this pointer is
neither a live hardware inventory nor permission to open/reset/flash a board.

## Integration and active work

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
- Latest delivery: `codex/background-recording-owner` from `0ed1608`,
  [PR #7](https://github.com/floewald/cansim/pull/7), tested code `2ba905b`.
  [background owner checkpoint](background-recording-owner.md). Software-only
  application intake and Stop/join semantics, not a native ESP/UI binding.
  Eight focused tests and `cargo xtask check` pass; targeted review closed its
  test-race finding. Integrate this verified slice before the native H1 binding.
  If already merged, start that binding from synchronized main; do not rebuild
  the completed background owner or feed recording from UI polling.
  Resume: `cargo test --locked -p cansim-application --test background_recording_contract`.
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
health/reopen are implemented using the setting bound at Start. Follow integration
with native-window acceptance and separately authorized live ESP recording
intake/acceptance, then **R2L/M2a long-running capture**.
Persistent catalog/import and physical latest-message freshness need separate
contracts. Do not reimplement the completed recorder layers.

Start from the [backlog triage](../backlog.md#next-slice-triage--2026-10-09) and
[milestone roadmap](mvp-milestone-roadmap.md). Next focused application check:
`cargo test -p cansim-desktop --offline finite_recordings`.

## Historical hardware checkpoint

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
