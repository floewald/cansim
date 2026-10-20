# L1a — segmented RX-v2 prefix storage

Base `eb3ace47a0fce837979067a9a5a6c8cbce0233c7` (PR#96 integrated).
Branch `codex/segmented-recording-prefix`. Software-only storage checkpoint of
[L1a](long-running-recording-foundation.md), consuming the reviewed byte policy.

## Bounded outcome

Append existing typed records beyond8192 entries across linked, byte-limited
trace files with bounded writer memory. Reopen1..256 records with a sequential
verified scan and fixed entry buffers, not a full-run Vec or segment catalog.
This prefix format is always incomplete or damaged: no clean run finalization,
source summary or source Stop can be inferred from segment closure. Producer-bound
terminal commitment is the next checkpoint, before live-owner attachment.
Existing finite archive/stream formats and their readers remain unchanged.

## Private prefix format

- A create-new private directory owns `run.pending` and numbered
  `segment-00000000000000000000.csrg` files. Explicit magic `CSRXSG01`, nonzero
  128-bit run ID, source origin/adapter/channel, trace/run limits and action bind
  the run. This is correlation/integrity, not hardware identity/authentication.
- Each header also binds segment index, first global record index, previous
  segment checksum and header CRC32C. `run.pending` is the initial header and
  is charged once to the first trace and cumulative budget. It is never removed
  by this checkpoint. Unsupported/corrupt run headers reject.
- Bounded entry frames have a u32 body length, kind, u64 global record index,
  existing typed payload and chained CRC32C. Record payloads stay at most4096
  bytes. A fixed footer carries the next global index; it closes only that
  segment. Old closure/new opening/new closure reserve are charged before
  rotation. Gaps, foreign/swapped files or corruption cannot reconnect a tail.
- File append ACK follows write/read-back/sync. First I/O/validation error
  latches; no retry, delete or overwrite. A configured limit closes further
  recording admission with its own typed reason, not a source fault or Stop.
  Explicit `close_prefix` may write the structural footer; Drop never does.
- Validate minimum structure plus one minimum-sized encoded record before
  directory creation. Creator refuses existing paths. Reader rejects symlink
  run roots/headers and never follows segment symlinks. Unknown files/gaps are
  damage, not evidence to silently import. No hostile same-user race guarantee.

## Acceptance / boundary evidence

| Claim | Test and nearest invalid case | Non-claim |
| --- | --- | --- |
| Policy → real writer | File sizes and cumulative accounting obey explicit limits; exact-fit, too-small, total-budget and stop/linked-next cases | Free space / filesystem allocated-block accounting |
| Writer → real reader | Generate more than8192 records incrementally, bounded page at tail, exact order/source/run; real C fixture records roundtrip separately | Live owner migration / RSS or load measurements |
| Segment continuity | Missing/swapped/foreign segment, corrupt/truncated entry and unexpected trailing data expose only the verified prefix | Cryptographic tamper resistance |
| Failure truth | Inject write/sync/next-header/close failure; pending remains and later append refuses; close/drop never publishes Finalized | Universal power-loss guarantees / source Stop |
| Compatibility | Existing finite archive/stream focused regressions stay green | New native/CLI/Settings integration |

TDD and one targeted review for byte bounds, continuity, partial-I/O and false
completion; focused checks at checkpoints, one full core gate at completion.
No hardware access, UI controls, production sizes, new dependencies or audit
migration. A directory scan is bounded-memory but not constant-I/O time indexing.

## Implementation evidence — 2026-10-20

The initial missing API test failed before implementation. Focused regressions
then exposed and repaired three reader edge cases: an inventory gap must not
discard valid earlier segments, a header must consume cumulative budget, and a
record must leave the same closure reserve as the writer. Ten integration tests
cover8300-record growth, actual portable-C evidence through real Rust admission,
exact-fit/one-byte-short and oversized entries, limits, late gaps, foreign files,
every byte cut/corruption of a small trace and symlink refusal. Six private tests
exercise reserved bytes, stop-policy tails, counter exhaustion and
write/sync/rotation/closure uncertainty. Read-back
visibility after an uncertain sync can exceed the writer's acknowledged count;
neither count is a complete-run or source Stop receipt.

The prefix reader scans the whole verified run even for a small requested page;
it is bounded-memory, not constant-time or representative-load verified. It
performs regular-file/symlink checks but does not promise hostile same-user race
resistance. Partial creation is preserved, not silently cleaned or reused.

Focused result: all10 new integration tests and six new private tests PASS;
existing finite archive/page/stream regressions also PASS (19 integration tests).
One targeted review found the stop-policy tail case; its red-first regression,
guard and focused follow-up are PASS. No remaining review finding.

## Resume

Final core report PASS at runtime`c700869036ec6fb75eaaa453982feec53011c6e7`:
668 tests, format/lint and252 Markdown files. Local receipt
`target/cansim/validation/1792475543332936000-8600-0/` records unchanged clean
before/after samples and656770ms elapsed. Other profiles were not selected;
no native/frontend, representative-load or hardware claim is implied.

Delivery [PR#97](https://github.com/floewald/cansim/pull/97).
Implementation and review complete; verify integration and synchronize main
before another behavior change. Do not repeat this unchanged-runtime gate.
Next L1a checkpoint after integration: producer-bound terminal commitment and
complete-run finalization, still before live-owner attachment and Settings.
