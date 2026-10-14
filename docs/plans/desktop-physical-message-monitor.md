# Desktop physical message monitor — receive-only presentation

Base: synchronized main `fad8c83` (PR #22). Branch:
`codex/desktop-physical-message-monitor`. Preserve unrelated backlog edits.

## Bounded outcome

Add the completed physical latest-message projection to the existing native H1
receive-only panel, alongside the ordered trace and chart. No new serial reader,
command, timer-driven aggregation, recording control or H2 policy change.

The current native receiver has not migrated to the shared background duplex
owner. As an explicit interim presentation binding, it owns one bounded
`LivePhysicalFeed` beside its existing finite inspection and publishes each
accepted event exactly once. Both local append references must agree; a query
cannot read hardware. This is a display cache, not another canonical journal.
The existing 8192-fact native intake limit remains; do not claim indefinite
capture or S3/S4 completion. Removing that limit needs the planned owner/storage
migration, not silently evicting canonical evidence.

## Contract

- Reports carry an application feed identity and complete source/scoped message
  identity. Decimal strings preserve integer counts, references and both clocks.
  Preserve frame form, DLC/requested DLC, FD flags, capture point and provenance.
- One updating row per identity; stable presentation sorting is separate from
  the application's newest-observation ordering. No counts derived from the
  first 256 trace rows. Cached historical data is not continuity/freshness.
- Show retained-cache counts and explicit excluded/evicted quantities. Loss and
  protocol facts remain visible in the ordered trace, not message rows. No
  inferred ECU labels or online/offline classification.
- Raw selection only links the supplied reference. An unloaded trace row stays
  labelled unloaded; no page fetch or hardware action. Chart remains visible.
- Connection replacement clears old selection; late poll success/failure from
  a prior generation cannot replace the new report. Disable duplicate connect
  while pending. Explicit Disconnect remains the ownership release action.
- Browser preview continues refusing physical operations. No new preview
  hardware bridge, live source, port discovery or automatic reconnect.

## Evidence and stop condition

Deep lane for source/reference/count and asynchronous presentation boundaries.
Red-first DTO/native helper and browserless component tests, then one independent
read-only review of those named risks. Stop at PASS/actionable findings.

| Claim | Focused evidence / near miss | Not proved |
| --- | --- | --- |
| One reader, accepted events and raw references align. | Native pure admission helper; foreign source, empty start, more than first-page data. | Native serial runtime or background migration. |
| Complete raw identity survives DTO. | Standard/extended/remote/FD, bus/echo, boot/config, large integer time, independent sessions. | Physical FD or inferred ECU identity. |
| Table updates without growing per received sample. | Same key with new bytes/count, stable ID sorting, empty/remote/FD/excluded states, raw selection. | High-rate rendering/throughput. |
| Old source cannot contaminate new UI. | Deferred old poll success/failure after Disconnect/reconnect; passive chart/table selection. | OS/native-window lifetime or development reload. |

Final gates: desktop Rust tests/Clippy, frontend `npm ci`, build and aggregate
browserless tests, formatting and docs/diff checks. Core behavior unchanged:
reuse its completed focused feed/projection tests rather than rerun the full
core workspace suite. HIL/native-window/Windows/Linux and performance acceptance
remain pending. A browserless render is not native or physical evidence.

## Checklist

- [x] Red-first native and presentation regressions.
- [x] Native display binding and exact DTO.
- [x] Table, raw selection and stale-result guards.
- [x] Independent review, final gates and documentation.

Next: operator assessment of this table; then agreed calm-sage chrome/light
workspace styling and docking as separate slices. Generic TX, shared recording,
long capture, H2 migration and servo acceptance remain separate work.

## Evidence — 2026-10-14

The new component test first failed on the absent component; the native DTO
test failed on its absent mapping. The deferred real-component regression
then failed on duplicate Connect issuing two native calls. Pending/generation
guards now refuse that duplicate and ignore old poll success/failure after an
explicit Disconnect/reconnect. Poll failure leaves Disconnect available until
native closure acknowledgement; retained rows are historical, not recovered.

Native tests prove that 300 accepted non-motor observations yield one monitor
row/count 300 even though the raw page has 256 rows. Foreign source and intake
refusal do not publish display observations. DTO tests preserve standard versus
extended ID, Classic remote/FD form/flags, large integer timestamps, boot/config
and raw references. Core identity/eviction semantics remain in the reused
application query, not the DTO or frontend.

Independent read-only review PASS, no actionable P1/P2 findings. Final desktop
Rust suite PASS (42 tests), desktop all-target Clippy PASS, formatting PASS.
Markdown/local-link checks PASS (157 files), diff whitespace PASS.
Node 24.21.0 / npm 11.19.0: clean `npm ci`, TypeScript/Vite build and complete
`test:frontend` PASS. The first aggregate attempt exposed the shell test's
missing mock for the new component import; updated its module boundary, then
the full aggregate passed. Install reported unapproved optional package install
scripts; no approvals/dependency changes were made, and build/tests passed.

Visual QA rendered the actual table and existing shell using synthetic DTOs,
with the unrelated Settings component stubbed. Playwright inspected 1440×900;
table/labels fit without clipping. Screenshot and HTML remain ignored under
`output/playwright/physical-message-monitor.png` and
`output/playwright/physical-message-preview.html`. A missing favicon was the
only browser console error. The wrapper's registry lookup failed, so the
already cached Playwright CLI was used without installation. Isolated browser
and local preview server were closed afterwards.

This static visual check has no working native callbacks and is not native
window or HIL proof. No serial port, analyser, firmware, Arm or CAN command was
used. Sage styling, docking, H2 integration, live age/health, representative
load and indefinite recording remain unimplemented by this slice.
