# Bounded native guarded-v2 I/O diagnostics

Base synchronized `aa28dbf`, branch `codex/native-guarded-v2-diagnostics`.
Authorized software-only follow-up to the
[silent discovery attempt](../../hil/fixtures/native-guarded-v2-startup-2026-10-17.md).
One outcome: expose the existing original-I/O observer through native setup,
with offline evidence and a clear export receipt. No hardware run, firmware,
timeout/retry/policy change, root-cause claim or general logging service.

## Acceptance

- Opt-in checkbox before Connect; default off. Existing `DiagnosticSerial`
  wraps the same raw guarded serial stream, before packet adaptation; no second
  reader, changed I/O result or additional protocol write. Same 115200/50-ms
  opener. Bounds: 4096 events, 65536 bytes, 30 seconds from wrapper creation.
- Create-new private `serial.diag` beside optional trace/required audit before
  serial open. Preflight failure refuses opening, without deleting artifacts.
  Capture runs in bounded memory; no per-I/O disk writes or frontend polling
  copies. Final export occurs only after failed setup/source release or explicit
  resource join, outside the workspace lock. No retry/export-on-Drop.
- DTO/UI show collecting/exported/export-failed, file path, bounds and final
  counts/truncation/observer/export error. Diagnostics are optional evidence,
  not trace completion, command audit, device receipt or authority. Failure
  cannot replace the original transport/setup result or enable control.
- Real silent peer through raw observer → guarded adapter → native setup:
  three Discover writes and idle outcomes, no Ready/Start/Arm/audit, incomplete
  optional prefix, closed port/released reservation. Existing owner tests own
  exact retry timing; do not duplicate them with a new simulated clock engine.
- Near misses: disabled observer; failed storage before opener; truncation and
  post-close export failure; original partial-write/flush outcomes retained.
  Existing healthy native fixture still works and UI polling performs no I/O.

## Evidence / checkpoints

| Boundary | Owner/failure rule | Focused evidence |
| --- | --- | --- |
| Raw serial → existing observer → guarded grammar | One stream, unchanged reads/writes; limits independent of source | Actual scripted transport and reopened diagnostic text; silent and healthy cases. |
| Source closure → diagnostic export | Source closes before disk; no workspace lock spans export; one attempt only | Setup failure and explicit resource-close contracts; error/truncation remain diagnostic-only. |
| Native report → UI | Path and status factual; errors do not become capture faults or permission | Producer fixture plus actual monitor regression. |

1. Backend red/green observer/export seam, focused tests, checkpoint commit.
2. Small opt-in UI/DTO binding, focused producer/consumer tests.
3. One named read-only review (ownership/result independence and failure
   evidence), then final Rust/desktop/reference frontend/docs gates and PR.

Stop after software integration. Next physical step needs fresh named approval
for one diagnostic Connect with synchronized UART capture. Root cause, native
live chart/recording acceptance and TX/RX cycle remain pending.

## Backend checkpoint

Opt-in preflight/sole-stream wrapper and post-release export implemented.
Seventeen scoped native/module tests PASS: silent-peer original writes/idle
reads and incomplete trace; post-Ready audit-create failure; healthy capture
Stop versus resource join; blocked/failing export leaves status/lease/source
result independent; create-new, no retry and visible byte truncation.
Initial missing-observer red is saved in `/tmp/cansim-native-diag-red.log`;
focused green in `/tmp/cansim-native-diag-backend-checkpoint.log`.
Default-off DTO fixture remains producer-checked. No hardware opened.
Next checkpoint: opt-in UI and a shared exported diagnostic report fixture.

## UI checkpoint

Default-off pre-Connect checkbox and factual diagnostic receipt implemented.
The module's exact serialized collecting/exported reports (only destination
normalized) are consumed by the actual monitor regression. It checks opt-in
request binding, no export from display/polling, explicit unknown counts,
truncation/errors and diagnostics-only failure preserving native control hints.
Eighteen scoped native/module tests and six existing adapter diagnostics
contracts PASS; the latter cover original partial writes, flush uncertainty,
limits, exact hex and observer clock near misses without another framework.
This remains software proof; no serial/analyser/device has been opened.
Same-review completed-diff closure PASS for original I/O, source release/export
ordering, all consuming setup failures, lock scope and evidence independence.
Final gate is scoped to the changed desktop adapter/UI: all desktop tests and
all-target Clippy, existing adapter diagnostics contracts, reference frontend
install/build/aggregate, formatting and Markdown/diff. No core/application,
protocol/format or firmware implementation changed; do not repeat their whole
unchanged suites or any hardware attempt. Integration remains pending.
