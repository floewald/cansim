# Growing optional trace in the guarded workflow

Base `6e2a020f6d77e971ec8f0c9ceb6378e52dec20bb`, branch
`codex/guarded-growing-recording`. Software-only; no native window or physical
bench action. Follows the [one-workflow checkpoints](long-running-recording-foundation.md#native-integration-clarification--2026-10-20).

## Outcome and bounds

The existing guarded `start_recorded` attachment accepts the growing recorder,
without another user-facing mode. After each complete owner operation, publish
and drain settled raw evidence, rather than retaining the whole traffic history.
Command correlations, pending writes and mandatory audit remain independently
bounded and owned by the guarded policy. Finite callers keep their behavior.

The optional trace receives original settled records before display eviction.
Its producer commitment covers the complete offered history and actual source
summary. Source closure releases the connection before joining either storage
worker. A worker panic, uncertain closure, explicit recording close, storage
failure or size limit cannot fabricate a finalized whole-attempt trace.
Trace failure/limit does not revoke control; required-audit failure still does.

No audit capacity/request budget expansion, protocol or firmware change, Settings,
native integration, range index, load benchmark, soak or hardware claim. A growing
source receipt holds its terminal summary, not a whole-history record Vec; disk
pages are the canonical traffic history.

## Boundary and evidence matrix

| Boundary / claim | Evidence and nearest invalid case | Still unproven |
| --- | --- | --- |
| Guarded owner → bounded publication → real growing writer → reader | More than8192 original read records and old byte cap, then actual C-fixture Arm/Target/Disarm and Stop; two display records, exact persisted count and actual summary | Representative CAN rate, allocator/RSS, HIL and long-duration operation |
| Pending correlation and audit survive draining | Original settled command writes and correlated replies remain visible; audit Intent must be persisted before dispatch; finite tests unchanged | Unlimited control cycles (deliberately unsupported) |
| Optional versus required storage | Trace limit/explicit close/failure does not block audited control; audit failure still inhibits targets | Filesystem-wide crash durability |
| Source lifetime versus storage | Blocked optional writer cannot retain the released connection; panic/closure uncertainty cannot seal history | OS process termination guarantees |
| Provenance and terminal truth | Foreign/nonfresh storage refused; growing terminal binds actual ordered producer evidence; incomplete prefixes stay incomplete | Native UI presentation |

TDD: first replace the previous intentional growing-attachment refusal with a
positive composition test; it must fail before implementation. Reuse the current
guarded fake port and real C-produced fixtures. Synthetic delimiter reads provide
journal growth, not a claim of9000 CAN frames. Pace admission to storage in tests;
queue exhaustion remains an optional-recording fault, not source backpressure.

One read-only reviewer owns drain/seen ordering, terminal truth and independent
failure/lifetime policy. Stop review when actionable findings are resolved or it
passes. Focused tests during implementation; one final core gate at the completed
feature boundary, then record the exact tested revision and limitations here.

## Checkpoint

Plan and completed-diff review PASS with the same targeted reviewer; no
actionable P1/P2 finding. Initial positive attachment test failed at the old
intentional mode refusal before implementation. Finite attachment still uses
the old retained receipt; growing attachment drains between operations and
finishes through the actual producer commitment/source summary.

Focused coverage includes growth beyond8192 records and262144 bytes followed by
the real C-fixture control cycle, two-record display and bounded disk reopen;
pending audit ticket across drains; required-audit failure inhibiting Target;
trace limit/explicit close continuing beyond the old byte cap; blocked/failing/
overflow trace with source/lease release; worker/clock panic without a terminal;
and a finalized Failed source summary that remains Failed offline. Required
audit and control remain one cycle/32 entries; growth does not make commands
unlimited. Native callers still choose finite storage. Settings integration is
the next smallest slice, not delivered behavior here.

Final focused acceptance PASS:23 guarded-background contracts (including five
growing cases) and the repaired RX blocked-sink test in two separate focused
runs. One targeted review PASS, including the barrier correction below.

First final core report at`b72ba4c` failed in the existing RX blocked-sink test:
`seen.recv_timeout` returned Disconnected before append. Its capacity1 queue
could overflow during bootstrap before the writer entered append; the worker
correctly skipped storage after that failure, invalidating the test's assumed
ordering. The fake source returns idle for its first read, allowing the first
poll to publish just Discover, then waits at its second read until the sink
has entered that append. This test-only barrier establishes blocked-writer
then overflow, instead of relying on thread scheduling or increasing timeouts.
It changes no runtime policy. Failed receipt retained locally under
`target/cansim/validation/1792482883126904000-23386-0/`.
Review caught a P2 in the first barrier attempt: waiting on the first read
prevented publication in that same poll. The focused test failed before the
idle-first correction. No extra runtime change or relaxed timeout was needed.

Final core report PASS at`20d59c554fff78c2ed05c315483dd3df2effcdb2`:679 Rust
tests, formatting/strict lint and255 Markdown files. Receipt
`target/cansim/validation/1792483222464448000-25085-0/` records clean unchanged
before/after samples and698849ms elapsed. Subsequent delivery receipt changes
are docs-only. Native/frontend profiles were not selected; no HIL, firmware,
representative load/RSS, power-loss or soak acceptance is implied. Incident#86
remains unresolved.

Delivery [PR#100](https://github.com/floewald/cansim/pull/100). Verify integration
and synchronize main before the next behavior. Next: size policy in Settings
and the existing native attachment; no separate RX/control recording mode.
