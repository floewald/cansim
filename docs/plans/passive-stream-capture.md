# Finite passive capture into incremental storage

## Scope and acceptance

Connect the existing inward recording coordinator/local stream sink to a small
application capture service and the explicit-port receive CLI. Add paired
`--record PATH --recording-id ID`, mutually exclusive with `--snapshot`, and
offline `inspect physical-stream-v1`. Preserve existing receive/snapshot modes.

- Validate CLI options/output and create the recording before opening serial.
  Only the existing capability request and bounded capability-only retries may
  be written. No Arm, target, Disarm, flash, controller changes or ECU-port open.
- Application capture assigns contiguous local append order and appends/pumps
  one typed fact at a time, file-syncing before the next fact. Any admission or
  writer error latches the application attempt and forbids clean finalization.
  Serial/read/handshake failure or interruption drops the pending artifact;
  never finalize from cleanup. The 4096-fact artifact bound is an explicit error,
  not truncation. This synchronous low-rate tracer is not high-rate losslessness.
- Offline application analysis reuses the exact existing motor projection and
  bounded physical-history pages. Preserve raw clocks/source/loss/cursors.
  Unknown source retention is not presented as false/complete; unclean artifacts
  may expose historical samples but no continuity-valid latest value at the
  unknown tail. No device opens or physical authority in analysis.
- Normal bounded expiry closes serial before explicit stop/finalization. A
  finalized file with no capability or frames is clearly warned as no CAN proof.
  Failed artifacts report their output path for offline recovery.
- The opt-in bench run uses only `/dev/cu.usbserial-0001`, adapter 1/channel 0,
  five seconds; `/dev/cu.usbserial-6` remains powered but unopened. Save full
  artifacts in ignored `target/cansim/`, commit a small factual HIL summary.

## Evidence matrix

| Claim | Smallest evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| CLI has no new physical write authority | Parser/preflight tests and receive-path review | Conflicting/missing/duplicate record options, existing destination | Generic TX or native UI |
| Raw facts persist during intake | Application append/reopen test | Foreign source/writer refusal blocks finish | High-rate throughput or disk-full recovery |
| Offline queries preserve continuity truth | Stream analysis/cursor/projection test and CLI binary test | Loss and corrupt tail invalidate latest values | General signal database or live freshness |
| Real CAN survives incremental capture/reopen | Five-second receive-only HIL capture and offline inspection | Missing handshake/frames explicitly warned | Complete electrical capture or power-loss durability |

One focused read-only review checks failures/finalization and no physical TX.
Run focused application/CLI tests red-first, then one final `cargo xtask check`
at this completed capture feature boundary. Record real HIL outcomes honestly,
including any failed attempt. No UI changes, new firmware, generic transmission,
recording-health schema, protocol expansion, licensing or main-branch merge.

## Checkpoint / resumption

- [x] Application capture and read-only analysis contracts.
- [x] CLI record/inspect integration and focused tests.
- [x] Focused review, final gate and opt-in HIL capture/reopen.
- [x] Architecture/backlog/getting-started updates.
- [x] Commit and push checkpoint on `codex/passive-stream-capture`; no main merge.

Branch: `codex/passive-stream-capture`. Resume with
`cargo test --locked -p cansim-application --test physical_stream_capture_contract`.
Next after this slice: recording-health/diagnostic summaries, capability/channel
bindings and UI strategy; native recording controls remain separately scoped.

Focused evidence: four application contracts and three CLI contracts passed,
alongside existing CLI tests. A creation-error recovery-path regression was
added red-first after the single focused review; the reviewer found no remaining
blocker. Full `cargo xtask check` passed at this feature boundary. The
[five-second HIL run](../../hil/fixtures/passive-stream-2026-10-03.md) saved and
reopened 62 facts: 54 CAN frames, one capability and seven startup faults;
historical actual/target were 500/500. One capability-only retry was exercised.
No CAN command or firmware change was made. No root cause of the startup faults
is claimed. Full artifacts/logs remain ignored, and only the factual summary is
committed. Final documentation/whitespace checks follow the HIL summary edit.
