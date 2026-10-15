# V2.2b — guarded runtime/controller fences

Base synchronized main `4881c7e`; branch `codex/gateway-v2-tx-fences`.
Software-only continuation of the [RX tracer](gateway-v2-rx-runtime.md) and
[session target](../architecture/gateway-session-v2.md). No serial, ESP SDK,
flash, physical CAN, host owner, storage/schema, UI or generic transmitter.

## Outcome and boundaries

One opt-in portable guarded wrapper owns the existing RX runtime and existing
H2 one-use/expiry policy. It adds scoped Arm, one enabled target and Disarm,
plus a serialized synchronous enqueue seam and explicit later controller
completion. All calls go through this owner, never its embedded RX fields.
Reuse the actual v2 outbox/writer through private component helpers, not a
second queue or parallel fake state machine. Standalone RX mode stays RX-only.

- Guarded initialization requires the fixed Classic 500-kbit fixture profile.
  Ready grants no authority. Grants are checked per-boot counters combined with
  capture epoch, not authentication; 30-second expiry and counters never wrap.
- Validate full capture/configuration scope and grammar before policy mutation.
  Only a fixed standard data `0x100`/DLC3 target 0..1000 can reach enqueue.
  Reuse the existing policy's final expiry/one-use check immediately at enqueue.
  No automatic command retry; false enqueue means definitely not accepted.
  Ambiguous platform acceptance cannot be represented by false and needs a
  later platform binding contract before deployment.
- Reserve evidence capacity/sequence before grant mutation or controller call.
  Full queues/short writes/clock or counter exhaustion fail closed, preserve
  evidence and outstanding work, and never invent clean readiness/completion.
  Bound memory to the existing four-entry outbox, one control slot, one pending
  target and one outstanding controller record. No throughput claim.
- Fresh Start preflights with the real RX transition on a staged value, then
  cancels any pre-controller intent with old-scope sequenced rejection before
  Ready. Invalid/refused/duplicate Start cannot revoke a valid grant. Reusing
  the real transition avoids a separate validation state machine.
- Start while controller work is unresolved is Busy without replacement.
  Stop immediately fences new RX/TX and revokes grants. Pending target gets a
  sequenced cancellation. Already accepted work retains request/scope/TX ID;
  drain its real terminal before Stopped. Unknown remains unresolved: no
  automatic abort, retry, new Arm or successful replacement. A later explicit
  known controller result may resolve the work, not clear the host fault latch.
- Disarm revokes only the grant and cancels pending intent; it never cancels
  controller work or proves motor stop. Callback reentry cannot slip a command
  through a transition. Wrong completion IDs cannot retire outstanding work.
- Invalid/out-of-lifecycle ingress remains an explicit return to the future
  owner, without fabricated evidence scope. During a pending lifecycle fence,
  TX ingress is Busy rather than appended after a snapshotted Stopped boundary.
- Extend pure Rust admission only in explicitly selected guarded-evidence mode.
  It retains typed TX evidence in the shared sequence and checks controller
  result correlation/Stop disposition; it does not grant application authority,
  perform writes or replace the future pending-command owner.

## Evidence matrix

| Boundary / claim | Producer guarantee and consumer assumption | Smallest check / near miss | Still unproven |
| --- | --- | --- | --- |
| Policy → controller | Exact scope, fixed payload, final expiry and one-use checks; serialized with fences. | Actual runtime with enqueue spy: valid target once; expired, stale, canceled, repeated or malformed targets never enqueue. | ESP/controller timing and platform acceptance semantics. |
| Fence → writer | Old pending cancellation/accepted terminal precedes Ready/Stopped; Unknown stays outstanding. | Actual C output through Rust framing/admission; wrong completion, Busy Start, delayed Stop and short-write cases. | OS flush, peer receipt, host deadline/retries and physical effect. |
| Evidence → host | RX and TX share per-boot horizon; terminal matches accepted request/TX ID and Stop disposition. | Shared producer fixture, fragmentation and changed correlation/scope/floor near misses. | Canonical facts, durable audit and application authority. |

Deep lane: tests red first, one named read-only reviewer for fence/uncertain
controller/capacity ordering; close findings with focused regressions, not more
reviewers. Focused C/Rust/Release evidence first, one final core gate. Preserve
unrelated backlog, bench-plan and hardware-inventory edits. HIL stays pending.

## Checkpoint

Plan review PASS for fence/uncertain-controller/capacity ordering. Portable
guarded wrapper and explicitly selected Rust guarded-evidence admission now
implemented. Six new Rust tests consume 41 actual C-produced synthetic packets,
including mixed RX/TX sequence positions. Focused C/Rust and prior RX cases PASS.
Initial C test failed for missing component header; Rust tests for missing
guarded constructor/typed evidence. Active Start replay during controller work,
clock-failure grant revocation and retired TX-ID reuse each failed red before
their guards were repaired. No legacy expected fault was weakened.

Private shared helpers centralize outbox append/capacity/clock/sequence rules;
the standalone RX producer fixture remains byte-identical. Enqueue reserves two
positions at its call, not unbounded future RX capacity. Later outbox exhaustion
fails the whole component closed while retaining outstanding controller work.
Unknown emits its own result and leaves Stop pending. If a later known terminal
resolves the producer, the already-faulted host still retains its old horizon;
the later Stopped cannot be reported as a clean accepted boundary in that
attempt. A deliberate new owner attempt is separate from clearing that fault.

Implementation review found two P2s: expiry could orphan a separately owned
pending request before re-arm, and staged Start omitted cancellation's last
sequence position. Both regressions failed red before repair; expiry now emits
the original request's Expired outcome, and Start reserves cancellation plus
an available new floor before mutation (including full-queue refusal). Same
reviewer's focused closure PASS for both findings. Final normal C selection
14 PASS; Release selection 12 PASS. Six new Rust admission cases, nine earlier
RX cases, 30 codec regressions and seven legacy startup cases PASS. Final
`cargo xtask check` PASS (177 Markdown files); whitespace/diff checks PASS.
Code evidence applies to this delivery commit on unchanged base `4881c7e`;
only documentation receipts followed the final gate. Its local log is
`/tmp/cansim-v2-tx-fences-final-gate.log` (ephemeral, not a repo artifact).
Ready for integration; inspect Git/PR before resuming. V2.3 owner/bootstrap/retries, storage, SDK/platform and HIL
remain open. No deployed startup-repair claim.

Reproduce without devices:

```sh
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-host
cmake --build target/cansim/v2-envelope-host --target h1_gateway_v2_guarded_runtime_tests h1_gateway_v2_rx_runtime_tests
ctest --test-dir target/cansim/v2-envelope-host -R '^h1_gateway_v2_(guarded_runtime|rx_runtime)' --output-on-failure
cargo test --locked -p cansim-physical --test gateway_guarded_runtime_v2_contract --test gateway_capture_admission_v2_contract --offline
```

Combined regression evidence additionally uses the existing v2 grammar and
legacy startup composition commands from the [RX plan](gateway-v2-rx-runtime.md).
Normal C selection is
`ctest --test-dir target/cansim/v2-envelope-host -R '^h1_(gateway_v2_|portable_cores_tests|gateway_startup_vectors_consistency)' --output-on-failure`
(14 checks). Configure `target/cansim/v2-envelope-release` with
`-DCMAKE_BUILD_TYPE=Release`, build those v2 targets plus
`h1_gateway_v2_guarded_runtime_tests`, then run
`ctest --test-dir target/cansim/v2-envelope-release -R '^h1_gateway_v2_' --output-on-failure`
(12 checks, explicit CHECK assertions remain active under NDEBUG). The final
workspace gate is `cargo xtask check`; no frontend/platform or HIL check is implied.

Deliberate reviewed fixture generation only:

```sh
target/cansim/v2-envelope-host/h1_gateway_v2_guarded_runtime_tests > hil/fixtures/gateway-guarded-runtime-v2.hex
```
