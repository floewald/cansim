# Guarded-v2 chart from the existing source

Base synchronized `1218988` (PR #72), branch `codex/native-guarded-v2-chart`.
Second and final software slice in the current binding batch. No serial/flash/
CAN action, servo, new source owner, scripting/panel editor or layout redesign.

## Acceptance / boundary

- A pure bounded application projection consumes admitted v2 original records,
  retaining exact global record references and device clocks. Only strict
  standard Classic `0x101`, 8-byte motor-target-v1 status at AdapterBusCapture
  decodes; extended/FD/remote/invalid payload/local echo stays raw, not a sample.
  Concern/loss/fault/scope/backwards-time boundaries cannot gain connectors.
- Native queries use the same <=128-record passive page as the frame display,
  never another reader or recording path. Retain matching Ready's device time
  once at setup as a stable chart origin, not a new origin on every cache shift.
  Decimal-string clock/reference DTOs; subtraction precedes display conversion.
- The shared chart shows received actual/target observations with markers and
  step-hold connectors, stable capture-relative time, existing pan/zoom/follow,
  grid and left signal table. Point/row selection is local and source-bound;
  unloaded selection is labelled, never silently substituted or fetched.
- Cache omissions, source/query failure and closure remain visible. Values are
  retained fixture observations, not command ACK, measured shaft or live-freshness
  proof. View toggles/navigation cannot change source, recording or authority.
- Tests: exact codec near misses, real admitted record -> application -> native
  DTO -> actual component/chart, >2^53 clock subtraction and rolling cache with
  fixed origin. Existing command/recording guards remain passing.

One targeted read-only deep-lane review checks protocol identity, provenance,
continuity and rolling origin. Focused TDD, then one final Rust/desktop/reference
frontend gate. No unchanged firmware or physical attempt. Finite limits remain.

## Progress

- [x] Application projection and native DTO/origin binding.
- [x] Shared chart / raw selection and composition regressions.
- [x] Review and final relevant evidence.
- [x] Integration handoff to PR #73; inspect actual merge/sync state in Git.

## Evidence boundary

| Boundary | Guarantee / assumption, owner and failure | Composition evidence |
| --- | --- | --- |
| Admitted raw records → application samples | Exact packet anchor, concern-free bus capture and existing motor codec; <=128 records. Loss/concern/scope/time changes split connectors. No source mutation. | Three projection contracts: protocol/payload near misses, original anchor, fault/ingress/loss/scope/backwards-time boundaries and bounds. Concerned bootstrap initially failed its connector test, then passed with the boundary guard. |
| Existing source → native DTO | Matching Ready origin retained once outside page retention; decimal clocks and global raw references, no second reader. | 200 Rust-produced status packets through real transport/admission/owner; page eviction keeps Ready origin, and every sample resolves to a raw row. Scripted external I/O, C-produced scope template, not hardware. |
| Native DTO → chart / selection | Fixed-origin subtraction before Number conversion; received markers, step hold, no unloaded-row substitution. | Same native-produced fixture rendered through actual shared SVG; >2^53 clocks, rolling page and continuity tests. Real monitor tests row selection/eviction without additional calls. |

Focused evidence: application projection 3/3; native guarded contracts 12/12;
actual shared chart and monitor scripts PASS. Targeted completed-diff review
PASS for decoding/provenance, continuity, origin and composition; no blockers.
Final software gates PASS at `f1ad144` (chart code `bfd87cb`, test-only repair
below), base `1218988`: `cargo xtask check` including 218 Markdown files;
desktop 54/54 tests and all-target Clippy; format/diff checks. Reference Node
24.21.0/npm 11.19.0 offline `npm ci`, build and complete `test:frontend` PASS
at `bfd87cb`. No frontend/application source changed in the test-only repair;
the exact unchanged-tree comparison passes, so those gates were not repeated.
Both targeted chart review and narrow repair closure PASS. Integration:
[PR #73](https://github.com/floewald/cansim/pull/73). Later receipt edits are
docs-only; validate Markdown/diff, not another unchanged full suite.

Local logs: `/tmp/cansim-native-chart-{core,desktop,clippy}-repaired.log` and
`/tmp/cansim-native-chart-{npm-ci,build,frontend}-final.log`.
No native-window, Windows/Linux runtime, representative-load, indefinite
recording, firmware or physical behavior is proved by these gates.

## Gate-blocking repair checkpoint — 2026-10-17

At `bfd87cb`, frontend reference install/build/aggregate passed. The full Rust
gate failed five `session_v2_rx_stream` tests at their shared test-directory
creation (`AlreadyExists`), before any recording operation. Desktop final
tests/Clippy did not run after that fail-fast exit. Original log:
`/tmp/cansim-native-chart-core-final.log` (local, not a fixture).

| Hypothesis | Evidence / discriminating check |
| --- | --- |
| Recording/chart behavior regression | Failures precede the writer in unchanged test setup; not supported by these failures. |
| A prior run's directory collides with reused PID/counter names | Helper uses only PID and process-local counter; old directories remain. Force an occupied candidate to reproduce deterministically, without deleting it. |
| Other filesystem failure | Preserve and propagate non-collision errors; do not retry them or clear artifacts. |

Small repair scope: only this test allocator, with bounded create-new collision
handling, existing bytes preserved, and non-collision errors surfaced. No
production storage/format/authority change or broad test-helper migration.
Focused red/green first, checkpoint commit, then resume the remaining final
chart gates. Reuse the already-passing unchanged frontend evidence.

The occupied directory/file regression fails on the original helper with the
same `AlreadyExists`. Bounded (128 attempts), create-new test allocation repairs
it; all eight stream tests PASS, including preservation, non-collision error
propagation and exhaustion. Logs `/tmp/cansim-test-dir-{red,green}.log`. Existing
writer create-new refusal tests are unchanged. Other helpers are not migrated
by this checkpoint. Narrow review PASS; committed `f1ad144`. The resumed
Rust/desktop final gates above now pass. No old temporary artifacts were deleted.

Batch return point after integration: native UI walkthrough and freshly named
HIL receive/record/control acceptance. Request current roles/ports, isolated
wiring/termination/shared ground, actuator absence, ownership and exact action.
User deferred servo; analyser was removed. Do not repeat old CLI proof or infer
permission from attached hardware.

PR #73 merged at `c1e2010`; local main matched the verified tree. The first
[native HIL attempt](../../hil/fixtures/native-guarded-v2-startup-2026-10-17.md)
accessed the actual window but failed discovery before Ready: three locally
accepted Discover writes, no positive serial reads. Software gates above remain
valid; this is neither live-chart acceptance nor proof of a chart defect.
No repeat Connect/control was performed. Preserve the incomplete prefix and
add bounded native I/O diagnostics before requesting the next diagnostic run.
