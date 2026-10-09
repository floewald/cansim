# Finite recording controls — R2 groundwork

## Scope and base

2026-10-09: continue on `codex/hil-fault-bench`, base `22cd35d`, while main
integration awaits approval. This is a bounded application checkpoint, not a
new physical capture attempt or a completed recording UI.

Outcome: callers can stop intake explicitly and obtain one typed health
snapshot from the existing synchronous `PhysicalStreamCapture`. A stopped
attempt is not finalized; refusal/failure cannot masquerade as healthy capture.
Reuse the coordinator, writer and offline reader without changing file bytes.

Non-goals: native controls, arbitrary file access, background workers,
long-running capture, queue/retention policy changes, serial open, CAN control,
firmware changes or bus-completeness/power-loss claims. Tests supply fake gateway
events to the real local writer. No hardware is needed or touched.

## Contract

- `stop` closes admission without writing a clean manifest. Only explicit
  `finish` confirms local writer completion. Existing `finish` from Capturing
  remains supported; it stops first for CLI compatibility.
- A single health snapshot reports application lifecycle, coordinator counts
  and source/context, the existing 4096-fact container limit and the first
  typed failure. Counts distinguish admission from sink acknowledgement.
- Foreign-source admission leaves the domain coordinator unchanged, but the
  application aborts the attempt. Health must report Failed in that case.
- A writer rejection and an indeterminate result remain distinct; no retries,
  silent cleanup-finalization or replacement of the original failure.
- Calls in the wrong lifecycle state are refused without changing a previously
  stopped, finalized or failed attempt. Stop/finish is synchronous and low-rate;
  this checkpoint introduces no worker or performance claim.
- Finalized describes local structural completion only. It does not establish
  complete CAN reception, source continuity or measured motor position.

## Evidence matrix / acceptance

| Claim | Focused evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Stop closes intake; finish confirms storage | Real-writer integration test: Capturing → Stopped → Finalized, reopen before/after finish | Record/double stop while Stopped; record/finish after Finalized | Native controls, async drain |
| Health reports application refusal honestly | Foreign-source test, first failure stable across later refused operations | Coordinator still Capturing after source rejection | Serial rejection policy |
| Counts and writer failures remain distinct | Append/manifest obstruction and real 4096-fact limit; check admitted/acknowledged/pending and failure kind | Definite rejection versus indeterminate write; no clean manifest after failure | Disk-full/slow-device/HIL load |
| Finalized is not source completeness | Existing source-loss test plus health assertion | Finalized artifact with loss cannot supply current values | Live freshness |

## Workflow and checkpoint

- [x] One read-only adversarial plan review: false success, failure provenance,
  closed-state behavior and compatibility. Stop after actionable findings or PASS.
- [x] Add failing integration tests before implementation.
- [x] Implement the application boundary and pass nine focused contracts.
- [x] Run one final Rust workspace gate, update architecture/current work.
- [x] Prepare the verified slice for commit/push; no main merge.

Next focused command: `cargo test -p cansim-application --test physical_stream_capture_contract`.
Next UI decision: select the first capture source and save-location/trust policy
before wiring real Start/Stop controls. Completed presets are not live capture.

Review finding: append/manifest obstructions exercise indeterminate I/O, not
definite rejection. Added a real fact-limit rejection regression that checks
AppendRejected, admitted versus acknowledged count and first-failure stability.
No other actionable plan findings. The initial tests failed compilation on the
missing application Stop/health API before implementation.

Verification: all nine `physical_stream_capture_contract` tests passed, including
five new health/lifecycle regressions. `cargo xtask check` passed formatting,
all-target lint, deterministic workspace tests and 124 Markdown-file checks.
Existing finish-from-Capturing and CLI recording contracts still pass. No
frontend or firmware changed; no browser/native/HIL evidence is claimed.

The user selected app-managed local recordings by default with an override in
Settings. The [storage preference checkpoint](recording-storage-settings.md)
implements that boundary; export and runtime capture controls remain separate.
Virtual-first acceptance remains the default. This choice does not select an
async physical writer policy or a long-running recording format.
