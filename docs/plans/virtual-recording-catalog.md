# Virtual recording discovery in Analysis

Branch `codex/virtual-recording-catalog`, based on synchronized main `d4b88b0`.
The user selected a software-only restart catalog and wants clearer workspace
separation. Bench configures the virtual setup, Operate runs it, and Analysis
finds and inspects historical evidence. No serial, hardware or actuator action.

## Outcome and boundaries

After a saved virtual motor run and application restart, find it in Analysis
without opening another run; open its original immutable fact pages. The same
bounded discovery and selection are available to an authorized read-only MCP
client through the existing shared application owner. Discovery uses only the
host-configured `virtual-motor` recording root; clients never supply paths.
Keep the existing process-owned attempts and their live status distinct from
historical discovered artifacts. A listed candidate is not itself proof of a
valid or finalized recording: the existing reader determines that on Open.

Discovery must not block the owner lock on filesystem work, start a simulation,
modify files, or follow an arbitrary user-supplied path. Make bounded results,
overflow, unavailable roots and stale or invalid selections explicit. Preserve
the existing worker, inspection and page limits; no retries, automatic deletion,
physical recordings, full project management, replay or new authority.

| Claim | Evidence and near miss | Not established |
| --- | --- | --- |
| Restart discovery and immutable reopen | Actual saved virtual run, new owner, same root and original facts | Physical recording or power-loss durability |
| Safe bounded selection | Empty/missing root, excess entries, foreign handles and stale/deleted candidates | Arbitrary filesystem browsing |
| UI/API shared truth | Real application and desktop/MCP composition; read-only grant and invalid inputs | Physical API or a separate automation engine |
| Analysis separation | Native and React workflow without loading a new run; active session remains owned and Stop remains visible | General redesign or topology editing |

AI/API impact: covered in this slice using the same application discovery and
immutable reader, with explicit root binding, bounds, errors and examples. No
filesystem path input or physical operation is exposed.

## Initial native walkthrough — 2026-10-29

Fresh development executable at `d4b88b0` in a temporary app and local dev
server: Bench opened the example and showed the configured virtual topology;
Operate Start, target direction_1, Advance100ms, navigation to Bench while
running, Stop from Bench, return to Operate and Save all completed. Analysis
opened the saved `motor-target-v1` recording with nine finalized original facts.
No hardware, serial, AI grant or physical action. The native workspace split is
therefore exercised for this example, not a broad accessibility or platform
acceptance. Two visual observations: the ready toolbar says “memory only” even
when recording is available before Start, and Analysis shows the independent
completed motor-v1 example below the motor-target-v1 saved reader. Keep source
identities clear while addressing Analysis; do not infer that the example chart
is the saved recording. The temporary app and server were closed.

## Checkpoint

Implementation is locally verified. Red-first adapter, application, actual MCP socket
and React tests cover restart discovery and original facts, stale/root-rebound
handles, foreign paths, symlink replacement, explicit bounds and unclean prefix.
The empty-owner worker regression failed first and now passes. Native restart
walkthrough on the development executable found the earlier run in Analysis
without opening a new workspace and reopened nine finalized facts, including
the original `0x100` command and `0x101` status. No physical action.

Targeted review risk: identity, source truth and storage concurrency. A scan is
one background job, cannot queue control, and returns only opaque handles;
refresh/rebind invalidates them. Listing candidates does not claim they are
finalized. Existing reader validation and profile checking remain authoritative.
One found defect, empty-workspace polling during a read job, is regression-fixed.
The configured root is trusted local storage: candidate symlink replacement is
checked at Open but checks are not atomic against a hostile local filesystem,
and the existing reader does not reject nested symlinks. Hardening for that
threat model remains a named backlog gap, not an arbitrary-path API claim.

Core `cargo xtask report core` passed (285232 ms), native tests/strict Clippy
passed, and the Node24.21.0/npm11.19.0 frontend install/build/full aggregate
passed with unchanged sampled Git state. Receipts respectively:
`target/cansim/validation/1793278047551072000-21127-0/receipt.tsv`,
`target/cansim/validation/1793277950708257000-20514-0/receipt.tsv` and
`target/cansim/validation/1793278375433671000-23258-0/receipt.tsv`.
After the core/native gates, a UI-only review found that current-process refresh
could race a pending discovery. Its test failed first; the refresh guard and
bounded result validation pass the fresh frontend gate above. Rust sources,
native tests and core behavior did not change after their gates. One socket
suite timed out under concurrent compilation; a later serial run passed without
deadline changes. This is software and native virtual evidence, not physical
servo, other-OS or hostile-filesystem acceptance. Commit the verified local
slice; push and integration are separate authorization steps. Preserve unrelated
HIL edits and the separate Rust gateway worktree.

## Independent review and repair — 2026-10-29

The user authorized pushing and merging after a review agent examines the slice.
The agent found two P2 risks: an empty-owner discovery could be stranded or
misattributed when a shared client opens a workspace, and read-only job
admissions incorrectly advertised idempotence. Red-first React tests now cover
same-owner arrival, foreign in-flight and completed results, and delayed foreign
admission. Jobs carry the existing owner-scoped identity through admission and
completion; old foreign state is discarded. Tool-list tests verify read-only but
non-idempotent annotations for discovery, catalog Open, owned Open and paging.
The same independent reviewer passed closure with no further findings. The
[harness lesson](../engineering/harness-lessons-learned.md#2026-10-read-only-background-jobs-still-have-owner-and-retry-semantics)
captures both reusable boundaries. Previous gates above predate these changes;
re-run the affected core, native and frontend final gates before integration.

The next core gate failed in two parallel background-recording tests: one
observed missing recording state and one could not remove a nonempty test root.
One remaining root belonged to the failing test process. Both helpers used
only PID and clock nanoseconds, so a same-tick name collision is consistent with
the symptoms; the exact root chosen by each failed test was not logged. A
fixed-clock uniqueness test failed first; adding a per-process atomic counter
to the test-only directory helper makes it and the full focused integration
suite pass. Original temporary evidence and failed receipt
`target/cansim/validation/1793281750556647000-27446-0/receipt.tsv` are retained.
This is test isolation, not a claim about recording behavior or the hardware
incident. Re-run the core gate on the repaired tree.

Final repair evidence: core PASS in
`target/cansim/validation/1793281839701284000-27859-0/receipt.tsv`; native
test/strict lint PASS in
`target/cansim/validation/1793281682168803000-27224-0/receipt.tsv`; reference
frontend install/build/full aggregate PASS in
`target/cansim/validation/1793281661740544000-26396-0/receipt.tsv`. Each reports
unchanged sampled Git state. Native and frontend preceded the test-only root
isolation change; their production inputs did not change. The same reviewer
passed the narrow root-isolation follow-up. Final receipt-only documentation
receives the Markdown and diff checks, not a repeated full gate.
