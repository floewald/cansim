# R6 UART boundary and raw reset diagnostics

Scope: prepare an opt-in experimental firmware and host diagnostic for the
attempt74 watchdog investigation; no hardware access, flash, reset, servo or
CAN command is authorized here. The observed R5 evidence identifies a
watchdog category and stage10, not a root cause. HIL timing, boot/reset
retention and current device state remain separate from offline evidence.

The current firmware's HAL one-byte read performs a nonblocking IDF read,
followed only when needed by a one-byte timed read. R6 marks these separately
without changing timeout, ordering, SDK, watchdog configuration, or result
mapping. These additional writes still perturb scheduling: no claim of
equivalent realtime behavior or zero overhead. GPIO33 now marks each subcall
separately, so it drops between calls instead of preserving the single R5
outer interval. Keep no allocation or formatted output on the instrumentation path.

Explicit schema3 adds raw per-core ROM reset reason values to the existing
schema2 restart snapshot. Schema1/2 requests and existing fields must remain
compatible; unsupported schema3 must never silently downgrade. Raw codes are
current boot's sampled hardware information, not proven prior execution cause.
Retained breadcrumb still has the documented cold-reset/provenance limitation.
Old R5 firmware may reject retained R6 stage11/12 records after a rollback;
do not assume it can recover or reinterpret them. Schema2 replies from R6
project these substages to legacy stage10; schema3 preserves the distinction.
Define new breadcrumb stages explicitly, test absent, corrupted and old-schema
near misses, and keep the report within the existing framed payload bound.

| Boundary | Evidence | Near miss and remaining uncertainty |
| --- | --- | --- |
| UART read behavior | Fake IDF read seam checks call order, byte/result and exact timeout | Reset/preemption, compiler/runtime timing and SDK HIL are unproven |
| Retention and raw reset report | CRC/canonical schema3 tests and actual firmware→host collector | Unknown/malformed schema, previous boot provenance and ROM timing |
| Existing diagnostics and authority | Schema1/2 compatibility and no-control same-owner composition | Existing R5 campaign cannot claim schema3 without explicit support |

AI/API impact: diagnostic-only explicit CLI reports structured JSON and raw
receipt; no additional physical MCP authority. Native desktop/MCP schema3
presentation is deferred until a named product slice; CLI and campaign must
reject missing/old capabilities, not manufacture success. A build is not a
flash or permission to conduct a hardware run.

## Offline checkpoint

Implemented explicit guarded `diagnostic-raw-substages` feature: UART stage11
is the HAL-equivalent initial zero-wait read and stage12 its conditional timed
read. The two one-byte SDK calls preserve branch/result mapping in pure tests;
instrumentation itself is not timing neutral. Schema3 adds two raw ROM reason
bytes (255 means unavailable/out-of-range), reaching the existing 114-byte
maximum payload for a full failure report. Schema1/2 stay separate; schema2
projects new stage11/12 to legacy stage10. Old R5 firmware can reject R6-only
retained substages on rollback. `--raw-restart` and `--rust-r6` explicitly
select schema3; the campaign checks R5/R6 manifest/profile agreement. The
native desktop/MCP surface has not added schema3 support.

Red-first and focused tests cover split-read call ordering and timeout cases,
all interrupted RTC slot updates, maximum payload/truncation and downgrade,
actual guarded-producer→collector JSON, same-owner failure and legacy-stage
projection. A targeted review passed after documenting GPIO interval changes,
rollback, and explicit profile selection tests. No physical run occurred.
The dirty development cross-build `hil/artifacts/r6-development-1793252881099/`
succeeded and has `source_bound=false`; its final ELF exposes `uart_read_bytes`,
`esp_rom_get_reset_reason`, and the retained RTC journal. It cannot be used as
a source-bound deployment receipt. A clean post-commit build and explicit HIL
permission remain separate; healthy sessions do not prove schema3 reply support.

Final offline verification: `cargo xtask check`, standalone Rust all-target
tests and strict all-target clippy pass; 35 host Python tests and five image
packaging tests pass. The standalone schema3 producer→collector test rejects a
schema2 response rather than downgrading, and campaign profile validation
rejects an R5/R6 manifest mismatch. Logs: `/tmp/cansim-r6-core.log` and
`/tmp/cansim-r6-standalone.log`. These results do not establish device behavior.
