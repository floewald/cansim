# Bounded offline RX-v2 record pages

Base `c1402f2` (PR #49); branch `codex/session-v2-record-pages`.
Deep-lane software-only continuation of the recording foundation.

## Outcome and acceptance

Read selected zero-based record ranges from existing finite RX-v2 archive/stream
files with bounded working memory. Reuse the typed entry codec and CRC chain;
keep old files and the full-reader API compatible. Expose the path through
application and the offline CLI, not a storage-aware UI.

- Page limits are 1..256 records; offsets beyond the verified prefix return an
  empty page. Return exact verified record count, optional next offset, source,
  recovery and original terminal summary separately from the selected records.
- Scan/validate the whole size-bounded file one entry at a time, including
  unselected records. Damage outside the page must still prevent Finalized.
  Memory is O(page + one entry), not O(file/history); scan time is O(file).
- Prefix recovery and pending-marker semantics match the full reader. Header/
  schema/oversize errors reject. Partial/corrupt entries stop at the first bad
  record; no stitching. A terminal summary is not proof of healthy capture.
- Existing full-reader callers use the same parser, avoiding two subtly
  different integrity implementations. Full reads still intentionally collect
  the finite prefix. No new format, disk index, stable cross-file cursor,
  concurrent-writer snapshot guarantee, time query or indefinite capture claim.
- CLI range flags are offline-only and strictly validated before any I/O;
  use record offsets, not CAN-frame counts or device-clock positions.

## Integration evidence and stop condition

| Provider → consumer | Guarantee / near miss | Evidence and non-claim |
| --- | --- | --- |
| Real archive/stream writer → shared parser → page | Selected typed values/clocks unchanged; corruption before/after selection and pending footer invalidate completion | Real-file contract tests plus bounded-read private seam; no hostile concurrent mutation proof |
| Application → CLI | Exact range/count/recovery labels, no source access | Offline subprocess/unit checks; no native UI or HIL claim |

TDD: add failing page contracts before implementation, then focused old/new
storage and CLI tests. One targeted read-only adversarial review of recovery
outside the selected range and memory bounds; stop at closed findings. Final
`cargo xtask check` once, Markdown/diff checks and manual offline reopen. No
hardware, firmware, authority or frontend changes.

## Checkpoint

- [x] Page contracts first failed on the missing API; four new real-file
  contracts now pass alongside all seven archive/five stream regressions.
- [x] Shared streaming parser and inward application route. Private bounded-read
  test scans 8192 records while retaining one; fixed per-entry reads, no
  whole-file allocation. Full finite API remains compatible.
- [x] Eight CLI tests pass, including strict offline-only range options and
  actual-C demo → real writer → application page → rendered output/tail damage.
  Usage discovery first failed and is corrected. No hardware opened.
- [x] One targeted plan/diff review PASS, no actionable P1/P2. Full
  `cargo xtask check` PASS: 542 Rust tests, format/lint and 192 Markdown files.
  Log `/tmp/cansim-v2-pages-final-gate.log`; whitespace inspection passes.
- [x] Integrated through PR #50 at `a98ab24`; main synchronized, identical
  product tree. Next: [demo decision checkpoint](demo-delivery-checkpoint.md),
  not reimplementation or another unchanged gate/HIL repeat.

Manual offline smoke PASS: existing
`hil/artifacts/session-v2-recording-Ta2LG0/receive.csrs`, offset 100/limit 3,
returns only records 100–102, next 103, whole-prefix count 465 and original
Stopped/61-frame/no-fault receipt. SHA-256 remains
`c39c42cd28e2ad94b549fc9946b60d759646859d4f3d9498f0ce2eaff1e6463a`.
Log `/tmp/cansim-v2-pages-hil-offline.log`. This reuses saved HIL evidence;
it is not a new physical run. Native/Windows/Linux runtime, high-rate/indexed
queries, concurrent mutation, indefinite capture and guarded audit stay open.
