# Guarded v2 background command owner

Base synchronized `20a6911` (PR #62); branch `codex/guarded-v2-background`.
Next software-only part of the agreed guarded demo batch. This consumes the
already established fixed guarded owner, not a second transport or permission
engine. No opener/profile detection, firmware/native/UI change or HIL action.

This is the original finite-start receipt. The later native
[WT3b1 opt-in](python-defined-motor-workspace.md#wt3b1--repeated-explicit-cycles-without-reconnecting)
uses the same one-slot mailbox without the eight-lifetime-admission ceiling;
the application owns its explicit32-cycle control budget. Default one-cycle
starts retain the original admission limit. No historical result below is
relabelled repeated-cycle or soak acceptance.

## Ready contract

- One worker owns bounded poll and all existing explicit Arm/target/Disarm/
  cancel operations. Starting it never stages a command. Capture Stop,
  resource shutdown and audit finish remain distinct.
- Passive views expose an opaque session/revision selection token, command
  state, audit health and a bounded original-record cache. Queries do not poll
  transport or storage. No I/O, join or audit finish holds the view lock.
- One mailbox slot; at most eight admitted requests per finite owner. Each
  admission gets its own one-shot result receiver: staged into the existing
  audited owner or refused. Staged is not dispatched/persisted/controller/ECU
  success. No automatic retry, counter wrap or silent receipt eviction.
- Caller must supply the current view token; foreign/stale/closed/full/budget
  requests refuse. Worker polls intake before taking a queued request, then
  revalidates the token and existing owner policy. Any changed control state
  invalidates that selection, but ordinary status input does not. Pending
  persisted intent still uses the existing owner's ACK/expiry/fault checks.
- Cancellation/shutdown is checked between bounded owner operations, cannot
  preempt an already-running poll/write and does not retract dispatched work.
  Queued CancelPending runs after that poll and is not an emergency/priority
  stop; an ACK-ready intent may already have dispatched in that operation.
  Shutdown refuses queued work and closes source before joining audit storage.
  Retain an outer reservation until explicit source join even after failure;
  passive closed state grants no current permission or safe-stop claim.
- Catch worker unwind as uncertainty, never a fabricated definite refusal for
  work already taken. Drop only closes resources, never Disarm or finalization.
  Hang/abort/real I/O scheduling and sustained-load progress are not promised.
- Keep optional full-trace recording outside this component; mandatory audit
  cannot be detached. Closed owner is returned internally so explicit audit
  finish is possible only after source join. Preserve finite source bounds.

## Evidence matrix

| Boundary | Evidence / nearest invalid case | Unproven |
| --- | --- | --- |
| Worker → existing audited owner → real storage | Actual C-produced replies and real companion file: receive advances with no UI polling; explicit finite cycle stages, persists, dispatches and reopens outcomes | ESP/native/physical effect |
| Passive snapshot → mailbox → worker | Synchronization barriers: foreign/stale/full selection, fault before admission is consumed, ordinary status does not revoke selection; no write from reads | High-rate fairness, remote API security |
| Source/audit lifetime | Blocked sink and controlled source close show source releases before storage join, reservation held until explicit join; drop does not finalize | Hung calls, process kill or actuator stop |

Focused red-first contracts, one targeted review for stale selection, lock/I/O
ordering and closure uncertainty, then final relevant workspace gate. No
unchanged frontend/firmware suites repeated. Resume pointer updated before
leaving this slice; next is explicit adapter/setup and native composition,
then separately authorized HIL. Authoring/UI design discussion stays later.

## Checkpoint

- [x] Nine real-owner/real-file contracts pass, plus twelve existing owner
  contracts: autonomous staged full cycle/readback, stale/foreign/full/budget
  requests, fault before queued Arm, ordinary observation selection stability,
  original-record eviction/tail/foreign cursors, blocked audit cancellation and
  close-before-storage, source reservation through join, drop without finish,
  unwind and queued shutdown.
- [x] Red-first closure regressions: stale pending state after source close,
  and panic delaying Closed behind blocked audit destruction. Publish final
  owner state; borrow the owner across unwind so source closes and uncertainty
  publishes before the audit worker can join. No new permission/retry policy.
- [x] Plan and completed-diff review PASS: no actionable P1/P2 in stale
  selection, view-lock/I/O, reservation lifetime and closure uncertainty risks.
  Read-panic tests exercise unwind; taken-action sender disconnection is
  supported by stack/ownership inspection, not a dedicated injected stage panic.
- [x] Final `cargo xtask check` PASS at implementation `b41a67d`: 600 Rust
  tests, format/lint and 208 Markdown files. Log
  `/tmp/cansim-guarded-v2-background-final.log`. Subsequent receipts docs-only.
- [ ] Integration/sync and next-action receipt.

Next: explicit setup/adapter binding and optional full-trace composition, then
native controls/monitor/chart and a freshly authorized HIL cycle. The old
native H2 screen still uses v1; no current UI/physical demo readiness follows
from this background component. Do not recreate the owner/audit/profile layers.
CAPL-style authoring, reusable panel schema and rest-bus rules stay the later
design discussion, not an implicit new scripting runtime in this batch.
