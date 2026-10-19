# Owned guarded recording inspector

## Outcome — 2026-10-19

Branch `codex/guarded-recording-inspector`, synchronized main base
`9b30a0373394a1d548fe7d989dd6825a3faefcb9`. User accepted the recommended
save/reopen/inspect slice; include their W3a multi-signal/thicker-line backlog
note without implementing that separate display feature. Grey themes unchanged.

Open the optional `capture.csrs` belonging to a retained guarded attempt in the
current native app. Inspect bounded historical record pages, raw CAN rows and
strict existing motor projections. Reuse the application recording reader and
chart, not a UI parser, simulator, second source or new format.

## Acceptance / boundary

- Native request carries only the owned attempt token and decimal record offset;
  the native registry resolves its fixed file. No caller path, file picker,
  persistent catalog/import or fallback scan. Unknown/live/busy/no-recording
  attempts refuse. Source must be joined and the optional writer finished or
  closed before file reading; otherwise a concurrent writer is not a snapshot.
- Copy validated metadata/path under registry lock; release it before bounded
  reader I/O on a blocking task. Reads cannot finalize, close, retry or grant
  authority. Guarded command/audit policy unchanged.
- Fixed 128-record pages, exact string offsets/counts, next/previous navigation
  replacing rather than appending pages. Reader validates the whole finite
  prefix; recovery and original terminal source summary remain separate.
  O(file) scan cost remains explicit; no indexed/high-rate/indefinite claim.
- Render Finalized/Incomplete/Damaged distinctly; absent terminal Stop/fault
  metadata is unknown, not a fabricated clean capture. Typed records retain
  original host clocks; admitted frame projections retain device clocks.
- Existing strict motor projection and segment-relative chart show only loaded
  page observations, labelled historical/no live freshness or shaft feedback.
  Never connect curves across separate page loads. Raw-row/marker linking is
  local; unplotted record rows remain visible by kind.
- No automatic load on mount/navigation/attempt change. Duplicate and late
  old-attempt responses cannot replace a new selection; errors clear stale
  content and do not alter the live connection/command failure latch.

## Evidence matrix

| Boundary | Verification / nearest invalid | Non-claim |
| --- | --- | --- |
| Owned closed registry → real reader → DTO | Actual C/native source/storage test plus unknown/live/unclosed-writer refusal; file unchanged/no extra transport writes | Arbitrary import, hostile filesystem races |
| Real writer → bounded page DTO | Multi-page exact offsets, damaged tail outside page changes recovery, incomplete/absent summary | Native rendering, performance/indexing |
| DTO → actual component | Shared serialized producer fixture, local page/cursor, duplicate/stale/error/unmount and browser refusal | HIL, native WebView, OS runtime |

Deep-lane focused TDD, one targeted completed-diff review (path ownership,
reader integrity/bounds and stale UI/lifetime), one final Rust/core + native +
reference frontend gate. No firmware, serial/analyser or physical command.
The handshake incident remains open and unrelated to this read-only feature.

## Checkpoint

Budget checkpoint: plan and backlog only; no runtime/test implementation yet.
Keep this delivery branch for the bounded implementation; no PR/integration
claim until its evidence is complete. Next: add the lowest-layer failing native
owned-file/page tests in `guarded_v2.rs`, reusing `open_rx_session_v2_archive_page`
and the existing optional-trace composition, then the real DTO/frontend seam.
Focused native entry: `cargo test --offline -p cansim-desktop guarded_v2`.

Follow-on after this outcome:
normal setup driving Operate, then separately planned long-running storage.
Opening older files across app restarts needs catalog/import scope, not hidden
reuse of process-local attempt handles.
