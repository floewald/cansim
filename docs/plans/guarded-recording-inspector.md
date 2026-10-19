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

## Implementation / focused evidence

The original budget checkpoint was docs/backlog only at `e977275`; resumed on
the same branch without hardware access. The first native test failed for the
missing inspector method, then the real source/storage composition passed.
`guarded_recording.rs` now reuses the shared reader and motor projection;
the existing live frame/sample mapping was moved there unchanged for reuse.
The registry resolves the fixed path only after source join and a closed or
finished writer, including failed-setup prefixes; the blocking command reads
after releasing that lock. It makes no source, audit or recording writes.

`GuardedSavedRecording` is mounted in the actual monitor, disabled until that
boundary is eligible. Explicit Open and previous/next replace bounded pages.
Rows and received markers share local selection; structural recovery, original
source summary and historical page-local chart remain separate. Stale attempts,
eligibility changes, unmount, duplicate clicks and invalid/failed replies cannot
publish stale data or invoke connection/control commands.

Focused native guarded suite (20 tests), actual inspector/monitor browserless
tests and reference frontend build PASS. The real writer/reader DTO fixture
includes an empty recording, a valid motor status plus extended-ID near miss,
exact host clocks above the JavaScript integer horizon and the last page of a
130-record file. Native tests independently prove 128-row first-page bounds,
damage after the selected page, unknown summary for incomplete/damaged prefixes,
live/unknown/busy/unclosed-writer refusal and unchanged file/transport output.

Targeted read-only completed-diff review PASS: owned path, stable closed writer,
full-prefix bounds/integrity, clock/identity and stale presentation lifetime;
no actionable P1/P2 finding. Final core/native/reference frontend gates are in
progress; no completed PR/integration claim yet. Resume
focused native entry: `cargo test --offline -p cansim-desktop guarded_v2`.
See the [operator guide](../user-guide/session-v2-recording.md#open-a-saved-guarded-recording-in-the-desktop-app).

Follow-on after this outcome:
normal setup driving Operate, then separately planned long-running storage.
Opening older files across app restarts needs catalog/import scope, not hidden
reuse of process-local attempt handles.
