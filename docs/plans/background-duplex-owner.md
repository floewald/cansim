# S2 background duplex owner

Base: `d641f507299691bc104ee379b47fb5654cb626d2`;
branch: `codex/background-duplex-owner`. Parent: [shared session](shared-live-session.md).

## Outcome and boundaries

One application worker owns a supplied H2 transport and the S2b incremental
state. It reads without UI queries and serializes only the existing fixed
Arm/Move/Disarm commands. An acquired S2a reservation is retained through
source failure until explicit join; transport closes before reservation release.
No serial adapter/native binding, firmware, UI, writer, generic TX or HIL action.

## Ready contract

- Inward port extends the existing control port with bounded ordered intake:
  typed observation, validated control response or bounded per-item fault.
  Polls must return within 50 ms and at most 256 items. Empty means idle;
  top-level failure means unavailable transport, not a successful end of data.
  Writes also require finite adapter deadlines; worker cancellation cannot
  preempt external I/O. Real deadline behavior needs the next adapter acceptance.
- Process every admitted batch item, including a valid tail after an error.
  S2b first-fault rules inhibit new Arm/Move. Oversize batches fail visibly;
  they never authorize dispatch or manufacture an exact CAN-loss quantity.
- Raw pages use a read-only shared feed handle; state snapshots are published
  separately. No source poll/write, factory, join or callback holds a view lock.
  Queries never drive intake. Raw references keep the existing feed identity.
- A bounded nonblocking mailbox (1..=32 entries) admits commands only for this
  session and a supplied current authority revision. Read a bounded batch before
  dispatching at most one command, then revalidate revision and S2b policy.
  Revision changes on lifecycle/capability-scope/fault changes, not ordinary
  status frames. Track transitions per item, even if restored in the same batch.
  Admission is not dispatch, controller acceptance or ECU effect.
- Each admitted command gets one bounded reply receiver: dispatched request ID
  or typed refusal. Full/closed/stale mailbox is explicit; replies are not
  silently evicted. Dropped receivers do not cause retry. No automatic command
  retries, including uncertain writes. Command counters never wrap.
- Cancellation is out-of-band, checked before factory and before dispatch.
  Drain an already-returned batch; refuse queued commands and close the source
  before join releases the reservation. Retain snapshots/faults after closure.
  Stop/Drop is resource shutdown, not operator Disconnect or confirmed Disarm;
  S4 must keep its existing explicit Disconnect guard. No actuator-stop claim.
- Panic/unavailable worker closes intake and latches uncertainty; no automatic
  restart. Poisoned view locks fail closed. Abort/hung port/OS failure is not
  guaranteed bounded cancellation; real port deadlines need adapter acceptance.
  Idle waits are paced and wakeable. Host receipt time is worker-relative only.

## Evidence matrix

| Claim | Smallest evidence / near miss | Unproven |
| --- | --- | --- |
| Autonomous bounded intake | Scripted channel source supplies >8192 facts without queries, independent raw readers and exact omissions | Physical throughput, native rendering, elapsed-time soak |
| Guarded fair dispatch | Controlled polls place fault/response before queued command; lifecycle, stale revision/session, mailbox-full and uncertain write checks | Wire timing, firmware and actual CAN/servo effect |
| Tail evidence survives faults | Valid/error/valid batch plus later status; state stays faulted | Durable failure export and hardware recovery |
| Ownership and close ordering | Instrumented source Drop, retained reservation, blocked factory/poll, uncertain writes and synchronized join/queue refusal | OS-wide exclusion, real I/O deadlines, hung external calls and forced process exit |

Use synchronization barriers/channel acknowledgements, not sleeps, for decisive
thread ordering. One targeted independent review names stale queued authority,
view-lock I/O and close-before-release risks; stop at PASS or actionable findings.
Focused TDD, then one core gate and affected desktop suite at completion.

- [x] Red-first contract tests and owner implementation.
- [x] Review closure, gates and docs.
- [ ] Commit/PR/integrate; inspect actual Git before next slice.

## Checkpoint evidence

Five initial contract tests failed against the scaffold. Twelve completed
scripted-port tests pass, alongside eight private application checks and the
18 existing H2 contracts. Additional red-first cases cover closure removing
current status and dispatch panic returning an unknown outcome instead of a
definite refusal. The reviewer found a capability change-then-restore within
one batch admitting stale queued Arm; the focused regression failed with an
actual dispatch, then passed with per-item constant-size authority tracking.
Finding closure is PASS; no remaining actionable defect in that finding's scope.
Final `cargo xtask check` passes (140 Markdown files); the affected offline
desktop suite passes all 39 checks. `git diff --check` passes. Tested code:
`486fc04cd2822635c62529b27c0f26818e8e9eb3`, base `d641f507`; following receipts
are Markdown only. [PR #12](https://github.com/floewald/cansim/pull/12) is ready;
verify actual merge/main status before starting the adapter checkpoint. The
integration checklist stays open until GitHub confirms it. No hardware was opened.
Native runtime, Windows/Linux behavior,
real I/O deadlines/load, durable recording and physical control remain unproved.

Resume: `cargo test --locked -p cansim-application --test background_duplex_contract`.
Next: real H2 adapter binding, then S3 persisted audit/record barriers and S4
native integration. L1 long storage remains open. Never infer HIL permission.
