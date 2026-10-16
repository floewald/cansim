# V2.4c — bounded finite storage worker

Base `3e05f2b`; branch `codex/session-v2-recorder-worker`. Software-only deep lane.

## Batch / outcome

Continue the agreed recording foundation across verified sequential PRs. First
provide bounded nonblocking record handoff to independent storage, then attach
it to the existing background RX owner without a second reader. UI, hardware,
guarded TX, indefinite storage and arbitrary mid-session recording intervals
remain outside these finite checkpoints. The existing format requires a whole
attempt prefix and a matching closed receipt; do not silently change that schema.

| Boundary | Producer / consumer rule | Failure owner / evidence |
| --- | --- | --- |
| Submit → queue | One producer; at most 256 queued bounded records plus one in flight; no disk wait | Full/oversized/exhausted queue latches refusal; barrier-controlled sink proves producer/status stay responsive |
| Queue → sink | FIFO, successful append alone advances acknowledged count | First failure/panic remains visible, no write retry or finish after failure; submitted is not persisted |
| Finish → sink | Stop submission, drain accepted prefix, then explicit receipt-bound finish | Missing/mismatched receipt or close/drop never invents clean completion; real local stream reopen verifies prefix |

Use TDD, focused worker tests, one targeted read-only review of ordering/failure
and boundedness, then one final `cargo xtask check`. No throughput claim: finite
8192-record source/format bounds remain. External sink calls cannot be forcibly
preempted; explicit join/drop may wait, never while holding a view/port lock.

## Checkpoint

Eight focused worker contracts pass after the missing-API red. One review P2
allocation-bound finding was reproduced red-first: short content in an oversized
source allocation must not stay retained by queue/finish. Deep-copy bounded
content and release the original receipt before joining; no changed wire policy.

The first full gate also exposed an existing CLI test-directory collision:
`recording_source_failure_mapping_preserves_detail_stage_and_saved_prefix`
failed with DirectoryAlreadyExists in `/tmp/cansim-v2-recorder-worker-gate.log`.
Its helper used only PID/time, so concurrent same-tick allocations collided.
A deterministic fixed-time regression failed before adding a process-local
attempt counter. This is a test-only gate repair, not an application change.
No hardware/electrical/codec hypothesis explains that filesystem collision.

The same reviewer confirmed allocation-finding closure and inspected the small
test-helper correction; no remaining actionable findings. All seven CLI unit
tests pass, including the fixed-clock naming regression. `cargo xtask check`
passes (format, warnings-denied lint, Rust tests and 187 Markdown files) in
`/tmp/cansim-v2-recorder-worker-final.log`; whitespace checks pass. No native,
Windows/Linux runtime, firmware, hardware, disk-full or power-loss claim.

Next focused command:
`cargo test --locked -p cansim-application --test session_v2_recorder_worker_contract --offline`.

Next PR: attach this worker before source creation and deliver original settled
records directly, not via the evictable display cache. Failed recording must
not imply source Stop, lost CAN frames, actuator stop or restored readiness.
