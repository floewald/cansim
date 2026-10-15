# V2.1c — typed receive-evidence payloads

Base synchronized main `a37b67e`; branch `codex/gateway-v2-evidence-payloads`.
One bounded outcome: pure Rust/C session-tagged receive-evidence grammar.
TX request/result grammar is a separate next checkpoint because command/grant
and stale-request correlation need their own mapping. No runtime, canonical
admission, storage, firmware selection, serial or CAN action. Preserve unrelated
backlog/bench/inventory edits.

## Acceptance and evidence

Owning requirements: [R1–R4](../architecture/gateway-evidence-payload-v2.md).

| Claim | Smallest check and near miss | Still unproven |
| --- | --- | --- |
| R1 exact identity/clock values survive Rust/C | Shared actual C vectors; zero epoch/nonce, nonzero provenance and nonzero event request ID rejected; different session and MAX scalars round-trip. | Current-session admission, horizon/fence or live clock alignment. |
| R2 exact Classic identity/form and raw bytes | Standard/extended same numeric ID, remote requested DLC vs data length, bus/echo; reserved FD flags, excessive ID/DLC and padding rejected. | Platform support, controller delivery or ECU effect. |
| R2 truthful health/capability/loss | Every state and count knowledge round-trip; unknown nonzero/exact zero, unknown reason/flags/state fail. | Actual loss quantity, safe hardware or freshness. |
| R3 bounded pure rejection in both directions | Every truncation/trailing body; C sentinels/enum narrowing and Rust mutable-value checks. | Runtime state, queue policy, persistence or throughput. |
| R4 producer/consumer agree | C produces versioned framed fixture; real Rust envelope/typed consumer and fragmented stream checks exact bytes. | Runtime lifecycle and HIL; synthetic vectors are not original captures. |

Boundary: C evidence codec guarantees bounded identity-tagged grammar; Rust
codec assumes only envelope validity, then checks the entire body. Neither
owns live admission. The later single session owner supplies target/host clock
and checks Ready/order/authority. Old identities stay data, never silently current.

Deep lane: write failing contract tests before behavior, C-produced vectors
before claiming composition, focused Rust/C/Release checks, one read-only
adversarial implementation review for cross-language semantic and buffer safety,
then one final `cargo xtask check`. Keep legacy and startup regressions unchanged.

## Checkpoint

Rust/C implementation, focused checks, bounded review and final gate PASS.
No hardware accessed. Next: inspect/stage only this slice, commit and check
Git/PR integration before resuming. Do not recreate this implementation.

Reproduce without devices:

```sh
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-host
cmake --build target/cansim/v2-envelope-host --target h1_gateway_v2_evidence_tests h1_gateway_v2_payload_tests h1_gateway_v2_codec_tests h1_portable_cores_tests h1_gateway_startup_vectors
ctest --test-dir target/cansim/v2-envelope-host -R '^h1_(gateway_v2_|portable_cores_tests|gateway_startup_vectors_consistency)' --output-on-failure
cargo test --locked -p cansim-physical --test gateway_evidence_payload_v2_contract --test gateway_session_payload_v2_contract --test gateway_packet_contract --test gateway_packet_v2_contract --offline
cargo test --locked -p cansim-application --test gateway_startup_composition_contract --offline
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-release -DCMAKE_BUILD_TYPE=Release
cmake --build target/cansim/v2-envelope-release --target h1_gateway_v2_evidence_tests h1_gateway_v2_payload_tests h1_gateway_v2_codec_tests
ctest --test-dir target/cansim/v2-envelope-release -R '^h1_gateway_v2_' --output-on-failure
```

Deliberate reviewed fixture generation only:

```sh
target/cansim/v2-envelope-host/h1_gateway_v2_evidence_tests > hil/fixtures/gateway-evidence-payload-v2.hex
```

Named coverage: `actual_c_vectors_preserve_identity_forms_counts_and_clocks`
covers R1/R4 and all 19 framed messages at every split point. The valid-CRC
invalid-field test covers R1/R2; exact-length and mutable-value tests cover R3.
Classic identity/remote near-miss and full DLC/identifier-boundary checks cover
R2. C checks equivalent negatives plus unchanged output, invalid enum narrowing
and null/oversized input. Checks remain active under `NDEBUG`.

TDD receipt: Rust first failed for absent module; C first failed for absent
header. After implementation the fixture count/consistency failed before
reviewed producer generation. Focused results: seven new Rust, six control,
six legacy/five v2 envelope, seven startup, eight selected C and six Release
checks PASS. Shared vectors are synthetic Cansim-owned output, not physical
capture. No runtime, storage, serial/SDK or authority behavior changed.

Bounded review PASS: R1–R4 semantics, C buffer/output staging, enum narrowing,
full Classic identity/form, loss knowledge and session/clock provenance. One
plan wording ambiguity (zero versus nonzero timestamp provenance) was corrected;
final implementation review has no actionable findings. No extra review round.

Final `cargo xtask check` PASS: format, Clippy, deterministic core suite and
173 Markdown files. Log: `/tmp/cansim-v2-evidence-final-gate.log`. Receipt-only
edits receive Markdown/diff checks, not another unchanged-code full suite.
Next smallest slice: session-tagged guarded TX request/result grammar, keeping
request identity distinct from the evidence lane when refusing stale requests.
Then portable runtime and actual producer/consumer lifecycle composition; this
codec checkpoint does not fix deployed startup behavior or authorize HIL.
