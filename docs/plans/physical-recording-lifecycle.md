# Bounded physical recording lifecycle

## Checkpoint outcome

H2d's next checkpoint is an inward-owned physical recording coordinator and
writer port in `cansim-physical`. Feed it already accepted immutable physical
history facts; retain their source, append order and typed evidence unchanged.
The coordinator owns its sink and a count-bounded queue for its entire lifetime.
No serial, filesystem, thread or UI dependency is introduced.

Physical intake cannot be paused like the virtual scheduler. Queue exhaustion
therefore latches a failed recording and stops admission; it never overwrites
accepted history or silently reports a clean finish. The failed status retains
the first refused append sequence outside the queue. This is recorder refusal,
not a fabricated CAN-frame loss count. Pending accepted facts may still drain
after overflow, but the failed recording may not finalize as successful.

Writer acceptance means only the port acknowledged an append. It is **not** a
disk sync or power-loss durability guarantee. Definite rejection and uncertain
append/finalization outcomes are distinct terminal failures, with no automatic
retry. The latter could duplicate evidence if retried. Writer errors remain
available in the returned operation error; status retains a stable failure kind.

## Acceptance and non-goals

- Validate positive queue capacity, source adapter/channel (including host
  last-known scope), and contiguous one-based local append order before admission.
  Invalid input does not consume capacity or alter state. Callers must handle
  refusals; they must not quietly discard an error and claim complete capture.
- Queue admission and sink-accepted counts remain distinct. Pump at most one
  fact per call, in immutable order. Fixed-size/bounded-payload physical events
  make a fact-count limit a memory bound, not a file-byte or throughput promise.
- Explicit stop closes admission. Finish is available only after stop and an
  empty queue, and is complete only after sink confirmation. Empty captures are
  allowed and do not prove a working bus. No sink action occurs on wrong-order
  calls or after writer failure/completion.
- Source loss/fault events are retained, not transformed into writer failure;
  a structurally complete recording can still describe a broken/lossy source.
- This checkpoint uses deterministic test sinks only. Existing snapshot-v1
  storage/inspection stays unchanged. Next connect an incremental local writer
  with recoverable-prefix tests, then a finite receive-only CLI capture. Do not
  claim continuous disk recording before those checkpoints.
- No physical transmission, firmware, controller, capability-retry, UI, new bus
  abstraction, generic testing framework or background-worker design.

## Evidence matrix

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Ordered immutable facts reach the owned sink | Focused lifecycle tests compare complete facts and context | Wrong source, host scope and skipped sequence rejected | Serial-to-disk integration |
| Overflow is bounded and never a clean finish | Capacity-one test retains first refusal and drains accepted prefix | Stop/finish cannot clear latched failure | Durable recording-health evidence |
| Stop and writer completion are distinct | Stop/drain/finish tests and operation counters | Finish while capturing/pending makes no sink call | Filesystem synchronization |
| Uncertain writes never replay | Append/finalize failure tests | Second pump/finish makes no writer call | Real I/O faults and crash recovery |
| Source fidelity remains independent | Loss event is preserved through sink completion | Source gap is not recorder overflow | Electrical bus completeness or high-rate performance |

Review once for false completion, dropped/duplicated facts and inward dependency
direction. Run red-first focused contract tests, formatting/lint for the changed
crate and `git diff --check`. As an independently compilable checkpoint, defer
the full workspace gate to the completed continuous-recording feature boundary.

## Progress and resumption

- [x] Red-first lifecycle contract tests.
- [x] Coordinator and port implementation.
- [x] Focused adversarial review.
- [x] Checkpoint verification and documentation; ready for commit.

Ten deterministic contract tests pass. The initial test compilation failed on
the missing recording module before implementation. The focused reviewer passed
the plan and initial implementation without actionable findings; supplementary
tests cover gateway/channel near misses and writer uncertainty during overflow
draining. No hardware or filesystem write behavior is claimed by these tests.

Checkpoint verification passed all `cansim-physical` tests, crate-targeted
Clippy with warnings denied, formatting, documentation validation (97 Markdown
files) and diff whitespace checks. The full workspace check is intentionally
deferred to the continuous-recording feature boundary, as specified above.

Branch: `codex/physical-recording-lifecycle`. Focused command:
`cargo test --locked -p cansim-physical --test physical_recording_lifecycle`.
Next: incremental local writer and verified unclean-prefix recovery; no UI
strategy decision or CAN transmission is needed for that checkpoint.
This follow-on is now implemented in the
[incremental writer checkpoint](incremental-physical-recording.md). Application
analysis and passive serial capture integration remain next; the lifecycle's
in-memory failure cause is not yet a durable recording-health fact.
