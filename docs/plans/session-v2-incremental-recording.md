# V2.4b — incremental finite RX recording

Base synchronized `597048c` (PR #41); branch
`codex/session-v2-incremental-recording`. Software-only deep lane. Build on the
verified archive codec instead of duplicating payload grammar or owner logic.

## Outcome and boundaries

Add an incremental finite writer, application recording facade and actual-C
demo composition. Records become readable while the supplied owner is still
capturing, independently of explicit recording finish. Existing post-close
archives/readers remain compatible. No UI, hardware access, firmware, guarded
TX/audit, background owner, indefinite recording or high-rate claim.

| Boundary | Producer / consumer rule | Failure owner / composition evidence |
| --- | --- | --- |
| RX owner → recorder | Append settled original records in exact order after each owner operation, including initial Discover and terminal Stop evidence | Caller stops composition on storage failure, without retry/implicit Stop; actual-C fixture through owner → incremental writer → reopen between polls |
| Writer → file | Create-new header, indexed CRC chain, bounded records/entries/file, reserve terminal overhead | Read-back and file sync before append acknowledgement; first failure latches, no retry or later finish |
| Finish → reader | Original receipt must match the appended prefix before a terminal entry; source fault/omissions stay independent | Interrupted/pending writer cannot look finalized, including fully written footer with failed sync/seal; immutable verified-prefix recovery |

## Acceptance

1. Use a distinct private stream magic/schema with the archive's existing typed
   entry codec. At most 8192 records, 4096 bytes/entry, 4 MiB including a reserved
   terminal entry. Writer memory is bounded by one entry, not retained history.
2. A create-new sidecar pending marker remains until terminal write/read-back/
   sync succeeds. It never modifies an existing artifact/marker; Drop leaves
   incomplete state. Pending final footer cannot expose a completed receipt.
   Reader supports both explicit file kinds, not an implicit protocol fallback.
3. Append validation, capacity, partial write, verify, sync or seal failure
   latches the first failure and refuses further mutation. No storage retry.
   A recoverable prefix can include fully written but unacknowledged bytes;
   integrity recovery is not acknowledgement or universal power-loss proof.
4. Finish checks exact count and encoded-prefix identity against the closed
   receipt. Invalid finish cannot normalize Capturing/Failed to Stopped or
   publish mismatched evidence. Capture Stop remains the source owner's concern.
5. Demo `--record NEW_FILE` writes after each operation; post-close `--archive`
   remains separate. Offline inspection handles either format. Hardware options
   refuse both recording modes in this slice. Storage preflight precedes demo
   owner creation. Physical recording/shared background integration is next.

Use red-first tests for between-append/drop recovery and wrong-prefix finish,
plus fault injection at private filesystem seams. Preserve earlier archive
regressions and user backlog/bench/inventory edits. One targeted read-only
review of uncertainty/finalization and source/recorder ordering, stopping at
closed findings; focused loops then one final `cargo xtask check`.

## Progress

- [x] Red-first storage tests failed on the missing stream writer API, then passed.
- [x] Incremental writer and pending-aware reader; five stream tests, seven
  unchanged archive regressions and 29 storage unit tests pass. Private seam
  tests cover partial writes, full-footer uncertainty, seal refusal, marker
  conflicts and capacity/finalization-reserve refusal before mutation.
- [x] Actual-C composition through the real owner reopens evidence before Stop
  and closes the source before recording finish. All nine owner tests pass.
- [x] Application facade and CLI `--demo --record`; both CLI tests pass. Manual
  record/inspect exits 0/0 with 49 entries and one synthetic Classic frame.
  Local artifact: `/tmp/cansim-v2-stream.yLi96p/demo.csrs` (not committed).
- [x] One targeted review passes. Its seal-order finding is closed: pending
  unlink is the final fallible operation. The reviewer independently reran all
  five stream tests; no additional review round was needed.
- [x] `cargo xtask check` passes: 509 Rust tests, formatting, warnings-denied
  lint and validation of 184 Markdown files; whitespace checks pass. Log:
  `/tmp/cansim-v2-stream-final-gate.log`. No native/hardware/load/power-loss claim.

Ready for GitHub integration; inspect Git/PR state before resuming. Only this
slice is staged/committed; unrelated user backlog/bench/inventory edits stay local.
Next: shared v2 background ownership and controlled hardware recording integration,
not UI polish, an increased finite cap or new physical access without preflight.

Next focused check:
`cargo test --locked -p cansim-recording-local --test session_v2_rx_stream --offline`.
