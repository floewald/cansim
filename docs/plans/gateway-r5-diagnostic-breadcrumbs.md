# R5 bounded gateway diagnostics — offline implementation

Status: offline implementation verified, 2026-10-28. No physical action authorized.
Continue the related investigation on `codex/rust-gateway-experiment` from
`e14ff32`; do not merge, reset the bench or change unrelated worktrees.

## Outcome and non-goals

Distinguish deliberate source failure, a blocked driver boundary and a new boot
on the next occurrence. Do not assume a timing defect, change CAN fault policy,
disable watchdogs, recover/retry, add control or claim historical root cause.
Existing R4 image remains installed until a separately authorized flash.

1. Opt-in same-owner first-fault retrieval at the background source's explicit
   non-panic runtime-failure closure. Freeze the original receipt first; keep
   transport/lease through one bounded inspection. No query in Drop, unwind,
   healthy Stop, ordinary resource-only close or default profiles. Existing
   uncertainty fences and diagnostic/source/export separation remain intact.
2. Diagnostic firmware retains a small checksummed two-slot RTC no-init record
   with boot identity, sequence, execution stage/phase, software time and first
   failure context. Validate before reading; reject cold/brownout/untrusted
   current reset reasons and interrupted/corrupted records. Freeze the prior
   snapshot before current execution overwrites RTC. No per-loop NVS/flash I/O,
   allocator, formatting, mutex, task/ISR or watchdog policy change on this path.
3. An explicit schema2 query/report adds reset reason and a bounded previous-
   boot breadcrumb to existing first-fault data. Schema1 remains byte-exact;
   unsupported peers are unavailable, not fallback-ready. Fixed maximum fits
   the existing envelope. Same pure codec feeds CLI/native historical JSON.
4. One diagnostic GPIO marks a deliberate first failure; another bounds
   external SDK work, while GPIO26 remains the completed-loop witness. Pins
   must be explicitly fixed/documented and free on this board; no probe move
   or physical GPIO acceptance is implied by a build.

The current reset reason cannot exclude an intervening uninstrumented cold or
brownout reset before the first invalidation store. Valid means a gated,
checksummed record, not proven electrical provenance or an immediate predecessor.
RTC memory is not nonvolatile storage. Retention across particular resets,
actual pin edges and overhead need HIL; power loss can erase it. Do not log
continuously on UART0 or add flash writes that could mask the suspect timing.
Crash/core dumps are deferred until the smaller breadcrumbs prove insufficient;
console output must not corrupt the binary protocol.

## Acceptance and evidence matrix

| Claim / boundary | Focused evidence and near miss | Still unproven |
| --- | --- | --- |
| Failure query retains original owner/receipt | Actual background owner/adapter/producer composition, once-only query before port drop/lease release; healthy, shutdown, panic and uncertain-write near misses | On-device failure reply and timing |
| RTC record is bounded and rejects torn/stale data | Pure word serialization/checksum/two-slot selection, every interrupted write prefix, bad version/checksum/reset, first-fault freeze | Hardware reset retention and corruption model |
| Firmware report and host agree | Actual runtime schema2 producer consumed by adapter/native JSON; legacy schema1 exact, wrong schema/ID/boot and invalid tags refused | Deployed firmware support |
| GPIO/retention wiring is buildable without policy changes | Pinned SDK cross-build/ELF section and packaging checks; safe/RX profiles unchanged | Electrical levels, timing perturbation and reset behavior |

Use red-first tests, one targeted read-only review of lifecycle/retention trust,
then focused application/adapter/native/standalone checks and one final relevant
root gate plus changed frontend/firmware checks. Keep logs ignored/local and
commit verified checkpoints only. No source-bound deployment claim from dirty
development builds; no push/merge or hour-long campaign in this slice.

## AI/API impact

Covered by the same typed adapter result and versioned historical JSON/DTO as
the UI; no screen-only evidence or new physical MCP authority. Document units,
previous/current boot separation, unknown retention, query limits and independent
export outcome. Physical MCP and automatic runtime crash recovery stay absent.

## Offline acceptance and review

Red-first background inspection and schema2 tests were followed by actual
background/adapter and Rust producer→production adapter composition. They
cover exactly one same-owned-port query on an observed failure, original Failed
receipt/blocked controls, ownership through port drop, shutdown race, panic,
healthy Stop, unusable reader and schema downgrade. RTC tests cover every
partial replacement and post-invalidation boot-store boundary, checksum/slot
ambiguity and sequence exhaustion. Cut zero deliberately demonstrates that an
intervening uninstrumented reset cannot be excluded. CLI raw decode and native
JSON/UI render preserve the previous/current boot distinction.

One targeted adversarial review found the cold-before-invalidation provenance
limit and stale README option description. Both were corrected and the same
reviewer closed them. No physical result is implied.

Final gates: `cargo xtask check` passes801 core tests and294 Markdown files;
standalone52 tests and strict all-target clippy pass; native112 tests plus the
new restart-JSON test and strict clippy pass; reference frontend build and full
aggregate pass, followed by focused changed-fixture tests; four image packaging
tests pass. A dirty development cross-build with the pinned SDK and explicit
guarded diagnostic feature fits the app partition and checks the100-byte symbol
in the allocated NOLOAD RTC section. It is not a source-bound deployment image.
Logs: `/tmp/cansim-r5-{core-gate,standalone-final3,standalone-clippy,native-final,native-json,native-clippy,frontend-build,frontend-all,frontend-final-focused,packaging-final,cross-final}.log`.

Hardware acceptance remains pending: reset retention, marker timing/levels and
overhead, pin availability, runtime reply and root cause. The no-query-on-silence
limit remains: an idle/silent gateway may not transition to source Failed. An
automated opening campaign still needs a separately tested supervisor and an
explicitly agreed profile; it must preserve first failure and its evidence.
