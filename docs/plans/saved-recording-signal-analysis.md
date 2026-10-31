# Saved virtual recording signal analysis

Branch `codex/saved-recording-signal-analysis`, based on synchronized main
`a93cdcc` (PR113 merged). Batch: saved recording analysis, then a separately
integrated bounded virtual Bench authoring slice; strategic architecture and
backlog discussion follows. No HIL or physical actions are authorized.

## Outcome and acceptance

Expose a loaded immutable recording page as original trace and a linked,
profile-specific motor-status chart. Decode only observed frames matching the
persisted `motor-target-v1` profile and its strict codec; unknown profiles and
near-miss identities remain raw. Each sample retains its original sequence and
virtual nanoseconds. Selecting a chart point selects its raw fact; changing page
or recording cannot retain a stale selection. Display is bounded to one page,
with no inferred history, replay, physical measurement or completeness claim.

| Boundary | Guarantee and evidence |
| --- | --- |
| Reader → shared application projection | Original typed facts and persisted profile determine decoded samples; exact-frame and profile near misses stay raw. Focused tests cover the decoder and recording producer/reader composition. |
| Application → desktop and MCP | Both use that one projection and preserve exact raw sequence/time; actual native DTO and MCP composition cover the same identity contract using their respective recordings. Invalid or foreign page does not populate the view. |
| UI | Page-bounded trace and chart link selection in both directions, clear source, units and prefix/finalization. Paging/source changes reset selection; navigation has no source mutation. Real React tests cover source identity and near misses. |
| AI/API impact | Covered: existing read-only recording job pages expose the same derived samples and raw references without GUI interactions; no new permissions or physical authority. |

Deep lane: decoder/evidence semantics. TDD lowest-layer and focused composition,
independent review for identity/provenance/continuity, then relevant core,
native and frontend gates. No generic decoder, arbitrary DBC, full-history
query, physical recordings, or topology model change in this slice.

## Focused evidence

The application decoder test first failed for the missing operation, then
passed for an exact observed status and rejected both the generic persisted
profile and extended-ID near miss. The existing MCP decoder test passes against
the same application operation. A native managed Start/action/Advance/Stop/
Save/reopen producer test verifies original sequence 8, virtual 100000000 ns,
target 750 and model 10, then generates the fixture used by the React reader
test. That test checks linked selection, page replacement and a sample with a
mismatched timestamp. The frontend chart is stubbed in this component test.
A native macOS walkthrough opened a saved nine-fact virtual recording, rendered
model 10 and target 750 ticks, and selected original fact 8 at 100000000 ns.
Other OS, display scales, longer histories and physical behavior remain untested.

Independent review of source/profile identity, raw/time links, continuity and
owner/paging behavior passed with no actionable P1/P2 findings. It did not run
tests; codec near misses beyond the selected cases retain existing codec tests.

The first core report failed in `active_storage_job_keeps_socket_inspection_revocation_and_maximum_page_bounded`
with a desktop request read error; its log does not identify the operation or
underlying I/O error. The named test passed in isolation with backtrace enabled.
The cause is unknown; the test helper now reports the tool name if it recurs.
No runtime timeout, retry or authority behavior was changed. The original
failed receipt is `target/cansim/validation/1793283277764449000-33648-0/receipt.tsv`.

Final software gates pass with Python 3.14 in the dedicated virtual environment:
core `target/cansim/validation/1793283567725538000-37681-0/receipt.tsv`, native
`target/cansim/validation/1793283277764463000-33646-0/receipt.tsv` and frontend
`target/cansim/validation/1793283277764465000-33647-0/receipt.tsv`. The later
test-only assertion compares the actual MCP saved status with its original live
sample; its focused socket contract passes. Production sources did not change
after those gates. No serial or HIL access occurred.
