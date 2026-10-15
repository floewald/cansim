# V2.1d — scoped guarded TX payloads

Base synchronized main `30bf180`; branch `codex/gateway-v2-tx-payloads`.
One bounded outcome: pure Rust/C Arm/MoveTo/Disarm and typed results under
[T1–T5](../architecture/gateway-tx-payload-v2.md). Finish V2.1 grammar, not
runtime, firmware, host admission, storage, generic TX, UI or HIL. Preserve the
unrelated dirty backlog/bench/inventory docs and all legacy behavior.

## Acceptance and evidence matrix

| Claim | Smallest evidence / near miss | Still unproven |
| --- | --- | --- |
| T1 scoped narrow requests | Actual C vectors through Rust; target 0/1000, same request ID/different nonce; zero tokens/epoch, target 1001, enable !=1, other ops fail. | Valid grant, profile, policy or enqueue. |
| T2 honest dispositions | Grant/Accepted/Terminal/Disarmed/Unknown vectors; zero TX ID, zero grant, expiry at/before event time and terminal Unknown fail. | Controller completion, cancellation or actuator stop. |
| T3 request vs evidence identity | Current-lane stale-scope rejection preserves original scope; wrong context/reason combinations fail, malformed no-context survives without invented identity. | Pending matching, sequence admission or bootstrap retention. |
| T4 strict bounded pure grammar | Every truncation/trailing/nonzero-ID violation, Rust mutable validation and C enum/output sentinel tests. | Runtime fault policy, timers or throughput. |
| T5 cross-language agreement | C-produced versioned vectors and fixture consistency; fragmented real Rust envelope/typed decoding. | Runtime composition, platform/SDK/native/HIL. |

Boundary: C emits scope-tagged control/result bytes; Rust assumes only envelope
validity and validates exact grammar. Owner still binds a result to the pending
request and the active evidence horizon separately. Rejection never grants,
and Unknown never retires outstanding controller work. No second state machine
or mock runtime is added. Largest body is 101 bytes with bounded cursors/buffers.

Deep lane: one bounded plan/implementation review for identity laundering,
uncertainty semantics, cross-language validation and C output safety; TDD before
implementation, focused Rust/C/Release first, one final `cargo xtask check`.
Keep seven startup regressions unchanged; synthetic fixtures are own-code output.

## Checkpoint

Pure Rust/C implementation and six focused Rust tests PASS with 28 shared
synthetic C-produced vectors. RX tests and C consistency still PASS after
extracting shared metadata/bounded-cursor helpers. Combined checks, Release,
implementation review and final core gate PASS. No hardware action authorized
or performed. Next: inspect/stage only this slice and commit/integrate; check
Git/PR state before resuming rather than recreating this implementation.

Request/result grammars remain separate entrypoints; decoder success is not
correlation/admission. C stages output; every truncation and trailing byte is
tested with unchanged sentinels. Unknown has its own tag rather than terminal
outcome 5. The C header result enum uses an explicit `RESULT` namespace so it
cannot collide with the existing Stopped disposition vocabulary.

Reproduce without devices:

```sh
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-host
cmake --build target/cansim/v2-envelope-host --target h1_gateway_v2_tx_tests h1_gateway_v2_evidence_tests h1_gateway_v2_payload_tests h1_gateway_v2_codec_tests h1_portable_cores_tests h1_gateway_startup_vectors
ctest --test-dir target/cansim/v2-envelope-host -R '^h1_(gateway_v2_|portable_cores_tests|gateway_startup_vectors_consistency)' --output-on-failure
cargo test --locked -p cansim-physical --test gateway_tx_payload_v2_contract --test gateway_evidence_payload_v2_contract --test gateway_session_payload_v2_contract --test gateway_packet_contract --test gateway_packet_v2_contract --offline
cargo test --locked -p cansim-application --test gateway_startup_composition_contract --offline
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-release -DCMAKE_BUILD_TYPE=Release
cmake --build target/cansim/v2-envelope-release --target h1_gateway_v2_tx_tests h1_gateway_v2_evidence_tests h1_gateway_v2_payload_tests h1_gateway_v2_codec_tests
ctest --test-dir target/cansim/v2-envelope-release -R '^h1_gateway_v2_' --output-on-failure
```

Deliberate reviewed fixture generation only:

```sh
target/cansim/v2-envelope-host/h1_gateway_v2_tx_tests > hil/fixtures/gateway-tx-payload-v2.hex
```

Named mapping: shared-vector/fragmentation test covers T1/T2/T5; valid-CRC field
and exact-length tests cover T1/T4. Stale-request test covers T3 (including
config, boot and nonce near misses); mutable-value test covers T2/T3/T4 without
granting or retiring work. C adds enum-narrowing/output-sentinel/null/bounds
checks. Producer output is Cansim-owned synthetic input, not a physical trace.

## Focused verification receipt

Rust first failed for missing TX module, C for missing TX header. Fixture
count/consistency failed before reviewed actual-producer generation. Six new
TX Rust checks, seven RX, six control, six legacy/five v2 envelope and all seven
startup regressions PASS. Ten selected C checks and eight v2 Release checks
PASS; negative/sentinel checks stay active under `-O3 -DNDEBUG`.

The same bounded plan/implementation review PASS covers rejection identity,
Unknown semantics, C bounds/output staging, enum validation and shared R1
layout. No actionable findings and no extra reviewer/suite round. Existing
runtime/storage/firmware behavior unchanged; source tests are not HIL evidence.

Final `cargo xtask check` PASS: formatting, Clippy, deterministic core suite and
175 Markdown files; log `/tmp/cansim-v2-tx-final-gate.log`. Only documentation
receipts followed; Markdown/diff checks suffice for those unchanged-code edits.
Next is V2.2 portable lifecycle/fences through actual queue/writer/controller
and real Rust consumer seams. No live v2 mode, SDK/flash/port/CAN action, durable
audit, native desktop, Windows/Linux runtime or representative-load claim.
