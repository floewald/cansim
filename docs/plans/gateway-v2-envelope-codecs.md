# V2.1a — strict gateway envelope codecs

Base synchronized main `d6b606a`; branch `codex/gateway-v2-envelope-codecs`.
PR #30 integrated the target session contract. This bounded slice implements
only the envelope/type vocabulary in Rust and portable C, not lifecycle payloads,
session transitions, discovery/serial owners, recording or firmware profiles.
Preserve unrelated backlog/bench-plan/inventory edits. No hardware actions.

The test-level/requirements clarification in the harness describes the evidence
used here; it adds no new framework, four-suite mandate or requirements copy.

## Acceptance and traceability

Owning wire rules are in the [v2 envelope contract](../architecture/gateway-packet-v2.md).

| Rule | Smallest planned evidence | Near miss / limit |
| --- | --- | --- |
| E1: exact 2.0 header/type/zero flags and bounded framing | Shared C-generated synthetic vectors decoded/re-encoded by both implementations. | V1 and v2 reject each other's packets; no fallback. |
| E2: integrity/length/size rejection | Focused Rust/C malformed-envelope tests, including valid CRC with invalid header. | Rejection creates no packet; C output remains unchanged. |
| E3: arbitrary fragmentation/recovery | Rust/C byte-stream checks at split points, concatenation, damage and oversize recovery. | Empty delimiters are not faults; a damaged copy cannot hide a valid tail. |
| E4: bounded, side-effect-free API | Fixed C buffers and Rust packet/stream bounds; opaque payload explicitly labelled. | Envelope validity is not session, payload, authority or CAN acceptance. |
| E5: legacy semantics unchanged | Existing v1 C suite, Rust packet contracts and seven startup composition tests. | Legacy still reproduces its old mismatch, not a runtime repair. |

TDD: add focused codec contracts first; run the new tests red, implement the
small API and generated vectors, then focused Rust/C checks. One bounded
independent review of wire compatibility/bounds/legacy isolation. Final core
gate once at merge boundary, plus portable C tests and Release fixture consistency.
No frontend/native/HIL or unrelated whole-system gate.

Named checks: `shared_c_vectors_decode_and_reencode_exactly` covers E1;
`valid_crc_does_not_admit_invalid_header_or_declared_length` plus C
`invalid_headers_leave_output_unchanged` cover E2;
`all_split_points_and_damage_keep_valid_tail_without_automatic_reset` and
`bounds_oversize_recovery_and_explicit_parser_reset` cover E3/E4.
See the [Rust contract tests](../../crates/cansim-physical/tests/gateway_packet_v2_contract.rs)
and [C checks/producer](../../hil/firmware/h1-portable-cores/tests/gateway_v2_codec_tests.c).
E5 reuses existing packet/startup contracts; no duplicated state model.

Reproduce without hardware:

```sh
cmake -S hil/firmware/h1-portable-cores -B target/cansim/v2-envelope-host
cmake --build target/cansim/v2-envelope-host --target h1_gateway_v2_codec_tests h1_portable_cores_tests h1_gateway_startup_vectors
ctest --test-dir target/cansim/v2-envelope-host -R '^h1_(portable_cores_tests|gateway_v2_|gateway_startup_vectors_consistency)' --output-on-failure
cargo test --locked -p cansim-physical --test gateway_packet_contract --test gateway_packet_v2_contract --offline
```

For a deliberate reviewed regeneration only:

```sh
target/cansim/v2-envelope-host/h1_gateway_v2_codec_tests > hil/fixtures/gateway-envelope-v2.hex
```

Never bless changed bytes without inspecting their contract meaning. The producer
runs its negative checks before output and uses explicit checks under NDEBUG.

## Return point

V2.1 remains open for typed lifecycle payload grammar/codecs. Then V2.2 portable
runtime fences and actual producer/consumer lifecycle composition, followed by
host/storage/platform migration and separately authorized HIL. Do not expose
these standalone envelopes as an operational v2 connection or change legacy
expectations to claim a repaired startup.

## Verification receipt

New contracts first failed because the v2 API was absent; after implementation,
the shared-vector test failed on the empty fixture. The C consistency check also
failed before reviewed producer output populated it. Final checks PASS:

- Five new Rust envelope contracts plus one valid-CRC/invalid-header unit check.
- Six existing Rust v1 envelope contracts and seven startup composition tests.
- Portable C v1 core, v2 negative/stream checks and both fixture consistency checks.
- Release/NDEBUG v2 checks and both fixture consistency checks; checks remain live.
- One bounded independent wire/bounds/legacy-isolation review, no findings.
- Final `cargo xtask check`: formatting, Clippy, deterministic core suite and
  169 Markdown files. Log `/tmp/cansim-v2-envelope-final-gate.log`.

Final receipt/comment-only edits use formatting/Markdown/diff checks; runtime
behavior is unchanged from the gated tree. No firmware SDK build, physical
port access, new HIL, native UI, sustained-load or actual session readiness is
proved. Unrelated dirty documents remain excluded. Check Git/PR integration
before resuming; next V2.1b is typed lifecycle payloads, not another envelope.
