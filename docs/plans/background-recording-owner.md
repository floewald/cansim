# Background finite recording owner — software checkpoint

Base: `0ed1608`; branch: `codex/background-recording-owner`.

## Outcome

An application-owned receive/record service that runs without UI polls. Reuse
the finite workspace and source-failure latch; do not duplicate storage or CAN
decoding. This checkpoint supplies the native service's source-ownership core,
not ESP port selection, Tauri commands or UI controls.

## Contract

- One worker lease per owner. Start binds settings/source and creates storage
  before invoking a host-supplied source factory on a named background thread.
  Start is an attempt receipt, not connection/capability proof. No TX interface.
- The source port returns typed receive batches and detailed staged failures.
  It must use bounded blocking reads (target maximum 50 ms) and at most 256
  events per batch. Persist each event in order; no second unbounded queue.
  A current batch drains before cancellation is checked again. Stop is not
  proof of draining the device/OS buffers or complete bus capture.
- Read-only status never polls a source. Source reads run outside the workspace
  lock. File I/O is serialized with status; this low-rate checkpoint promises
  no hard stop/health latency during slow filesystem operations.
- Stop validates its owned handle before cancellation, closes/joins the worker,
  then marks Capturing as Stopped. A failed attempt remains Failed. Finalize,
  reopen, Forget and replacement Start refuse while the worker lease remains,
  even if health is Failed. Finalize additionally requires explicit Stopped.
- Source failures and worker panic/batch-contract failures retain the first
  cause, acknowledged prefix and process-local bounded diagnostic detail.
  Earlier writer/admission failure is not relabeled. Internal lock poison
  refuses operations rather than pretending recording succeeded.
- Worker-local host receipt time begins before the factory; it is not a shared
  clock across attempts. Panic handling requires unwinding, not abort builds.
- Dropping the service cancels/joins, never finalizes. An unresponsive source
  cannot safely be force-closed; the port's bounded-read obligation is required.
  No forced thread termination or implicit retry.
- Existing eight-attempt and 4096-fact bounds remain. No format change, durable
  failure export, UI redesign, high-rate/long-running claim or hardware action.

## Evidence matrix

| Claim | Smallest evidence / near miss | Not proved |
| --- | --- | --- |
| Capture is independent of presentation | Channel-gated source runs while nobody polls status; exact real-file prefix after Stop | Native window/USB intake |
| Stop closes source before Stopped/finalization | In-flight batch + gated source Drop; premature Finish and duplicate Start refuse | Hard real-time stop or device-buffer drain |
| Faults retain exact prefix/first cause | Read/factory/panic and obstructed-writer tests; idle poll is not a fault | Electrical faults, OS/process kill, power loss |
| Failed worker cannot be silently replaced | Failed health still blocks Start/reopen/Forget until Stop joins; foreign handle cannot cancel | Process-wide port exclusivity, H1/H2 migration |
| Resource contract is bounded | Oversized batch fails without invented loss; existing writer fact limit | Representative load and soak |

TDD: lowest-layer source/real-file tests first, no sleep-based semantic proof.
One targeted adversarial review of worker lifetime, cancellation and false
finalization; stop at PASS/findings. Final gate: `cargo xtask check`; desktop
unchanged. No port opens or firmware/HIL verification.

## Checkpoint

- [x] Application source port, owner and channel-controlled regressions.
- [x] Review closure and local gate.
- [x] Documentation and verified commit/PR receipt.

Resume: `cargo test --locked -p cansim-application --test background_recording_contract`.
Next: bind the owner to the explicit H1 serial source and native recording
controls, with a shared native port lease before opening any hardware. Keep
H2 guarded control independent; no recorder from React polling.

## Focused evidence

- Five contract tests failed against the no-worker/no-lease scaffold before
  implementation. Seven contract tests and one in-flight cancellation unit
  test now pass; real files retain exact raw facts and absent/explicit manifests.
- One targeted review: P2 test race repaired by queuing fault inputs before the
  first poll. Same-review closure PASS. Added factory/read/source-close panic,
  storage preflight, bounded UTF-8 diagnostics and idle near-miss checks.
- Source errors are latched before source Drop; the lease remains until join.
  Storage refusal stops the batch without relabeling or inventing loss facts.
- Thread creation failure, internal lock poison, process abort/kill, native
  integration, physical timing, filesystem latency and sustained load remain
  unproved. The batch bound detects a port-contract violation after the source
  returns; it cannot bound allocations inside an untrusted port implementation.
- `cargo xtask check`: PASS (format, Clippy, deterministic core tests and 135
  Markdown checks). `git diff --check`: PASS. Desktop/frontend unchanged, so no
  native/frontend suite was rerun. No ESP port was opened/reset/flashed/controlled.

Tested code: `2ba905bdaed29ba27c94d07cf9cd5877574ef006`, based on
`0ed1608813a9b4f235fa3872863a2864ce2ce3f3`.
[PR #7](https://github.com/floewald/cansim/pull/7) carries this bounded outcome.
Only this documentation receipt follows the tested code; confirm no product
diff and rerun Markdown/diff checks. Merge the verified exact head under the
standing policy, synchronize main and verify identical trees before beginning
native binding. No branch deletion or hardware action follows.
