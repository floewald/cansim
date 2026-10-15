# V2.1b — typed session-control payloads

Base synchronized main `7f0ab37`; branch `codex/gateway-v2-session-payloads`.
One bounded outcome: pure Rust/C grammar for seven session-control operations.
No firmware, serial, state machine, current-fact mapping, typed evidence/TX
payload or recording migration. Preserve unrelated dirty docs.

## Acceptance / evidence matrix

Owning requirements: [payload contract P1–P5](../architecture/gateway-session-payload-v2.md).

| Claim | Focused check / near miss | Still unproven |
| --- | --- | --- |
| P1 exact cross-language byte grammar | C-produced framed vectors decoded/re-encoded by Rust and C; nonzero correlation; every truncation/trailing-byte variant rejected. | Request ownership or peer receipt. |
| P2 identities, state and epoch arithmetic | Zero nonce/identity epoch, illegal discovery-state/epoch pair, mismatched/overflowed Ready rejected; represent exhausted Start, maximum scalar values and distinct same-ID nonces. | Runtime fencing, dedup/retry/capacity policy. |
| P3/P4 truthful dispositions and refusals | Known terminal versus Unknown round-trip; invalid tags/outcome/TX ID/context/op and fabricated identity refused. | Actual controller completion/abort or safe actuator. |
| P5 pure, bounded and non-mutating rejection | C output sentinels and Rust encode/decode validation, valid-CRC invalid bodies; unsupported evidence/TX types rejected. | Bootstrap retention, persistence and physical readiness. |

TDD: tests before implementation, shared fixture consistency red before
generation. One bounded grammar review before implementation; a separate
implementation review covers C buffer/output safety and enum narrowing, which
the prose review cannot establish. No repeated broad architecture review. Focused
Rust/C first, final core gate once and Release consistency. Existing envelope
and seven startup regressions remain unchanged. No duplicate simulator.

Next after this checkpoint: typed session-tagged evidence/TX bodies still need
their own mapping, then V2.2 actual portable runtime/consumer composition. Keep
the parent V2.1 checklist open until that scope is implemented. New code may
not bypass legacy admission or expose an operational v2 connection. Verification
receipt below.

Reproduce without devices:

```sh
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-host
cmake --build target/cansim/v2-envelope-host --target h1_gateway_v2_payload_tests h1_gateway_v2_codec_tests h1_portable_cores_tests h1_gateway_startup_vectors
ctest --test-dir target/cansim/v2-envelope-host -R '^h1_(gateway_v2_|portable_cores_tests|gateway_startup_vectors_consistency)' --output-on-failure
cargo test --locked -p cansim-physical --test gateway_session_payload_v2_contract --test gateway_packet_contract --test gateway_packet_v2_contract --offline
```

Deliberate reviewed regeneration only:

```sh
target/cansim/v2-envelope-host/h1_gateway_v2_payload_tests > hil/fixtures/gateway-session-payload-v2.hex
```

Named mapping: shared C vectors/expected Rust values cover P1;
`invalid_but_crc_valid_values_do_not_become_session_messages` and
`encoding_rechecks_mutable_values_and_never_wraps_epochs_or_invents_identity`
cover P2/P3/P4. `every_truncated_or_extended_body_and_zero_request_is_rejected`
and C sentinel checks cover P5. All supported states/known terminal values
round-trip; evidence/TX types fail rather than becoming control.

## Verification receipt

The new Rust contracts first failed for the absent API, then three failed on
the empty vector fixture. The C consistency check also failed before reviewed
producer output populated it. Final results:

- Six payload contracts PASS, including all 18 shared framed messages, every
  truncated/trailing body, valid-CRC invalid fields and encode revalidation.
- Six legacy/five v2 envelope contracts and all seven startup regressions PASS.
- Six selected C checks PASS: legacy core, startup vectors, v2 envelope/payload
  checks and both v2 consistency fixtures.
- Four v2 Release checks PASS with `-O3 -DNDEBUG`; explicit checks stay active.
- Grammar review PASS; distinct implementation bounds/output/enum review PASS,
  no actionable findings. No broad second architecture round.
- Final `cargo xtask check` PASS (format, Clippy, deterministic core tests,
  171 Markdown files); log `/tmp/cansim-v2-session-payload-final-gate.log`.

Receipt-only updates use Markdown/diff checks, not another unchanged-code suite.
No SDK build, port opening, controller action or new hardware evidence. Shared
vectors are synthetic own-code output, not a captured physical failure. The
legacy runtime, recording bytes and original hardware evidence are unchanged.
Check Git/PR integration before resuming. Next is the remaining session-tagged
evidence/TX grammar, not redoing these seven control payloads.
