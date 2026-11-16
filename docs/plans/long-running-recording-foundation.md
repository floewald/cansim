# L1a — disk-backed recording growth tracer

Status: user authorized proceeding toward long-running recording on2026-10-19,
explicitly requiring a recording-size option. No runtime change, new file schema,
hardware run or long-duration acceptance is implemented by this plan.
This advances [R2L](mvp-milestone-roadmap.md#long-running-recording-milestone-r2l),
not panel authoring, generic transmission or the unresolved gateway incident.

## Starting point and delivery boundary

Current finite RX-v2 storage has8192-record/4MiB bounds; its owner also retains
the complete bounded history and finish requires that whole receipt. Rotating
files or increasing a timeout alone cannot make this path long-running.
See the [finite stream](session-v2-incremental-recording.md),
[worker](session-v2-recorder-worker.md) and
[owner attachment](session-v2-recorded-owner.md).

The current investigation branch keeps its original evidence and unresolved
cause. Do not append recording implementation to it or stack a dependent
feature branch. First resolve its documentation/integration disposition under
the [Git workflow](../engineering/git-workflow.md); then start the bounded L1a
outcome from synchronized main and record its exact base. Planning is not
permission to merge an unresolved investigation.

## One outcome

A software-only recording adapter accepts an incrementally supplied sequence
of existing typed RX-v2 records, grows across size-bounded disk segments, and
reopens a bounded historical page without retaining the whole run in memory.
No fixed short run-duration or record-count limit is substituted for growth;
configured total disk budget and checked counter exhaustion remain explicit.

This is a storage tracer, **not yet a long-running live capture**. The finite
owner, native path and required command audit remain unchanged until follow-ups.
Use small segment thresholds in tests; select production defaults and Settings
integration separately instead of inventing them during this tracer.

## Recording-size option — required product behavior

The user explicitly requires a configurable size limit. The storage tracer must
consume a validated byte policy from its caller, not bake a production size into
the file writer. The intended Settings controls are:

- **Maximum trace size:** a byte limit for one user-visible trace segment,
  including its headers, indexes/link metadata and reserved closure overhead.
- **At the limit:** explicitly stop recording, or continue into the next linked
  trace under the same run. Neither action restarts the connection, changes
  authority or silently deletes earlier traces.
- **Total recording budget:** a separate bound across the run's trace segments;
  rotation must not reset it. Disk-full and budget exhaustion stop the optional
  recording with a visible reason/prefix, not an endless next-file loop or an
  invented source Stop. Required command audit retains its independent policy.

Validate and snapshot the selected policy before recording admission. Settings
edits affect future recordings only. Distinguish internal storage chunk rollover
from user-visible trace rotation: internal chunks do not each get a fresh trace
or run budget. Do not expose a working-looking UI control until the selected
live recorder actually consumes this policy. UI persistence and production
defaults remain a follow-up boundary, not a reason to hardcode the tracer.

First implementation checkpoint: validated size/limit-action policy and exact
byte-reservation tests. Then connect that same policy to segmented writer/reader
tests within the L1a outcome; merely adding unused Settings is not completion.

## Proposed contract to review before coding

- Use an explicitly versioned private run container, never reinterpret existing
  finite archives/streams. Reuse typed entry codecs and their provenance,
  clock, raw-byte and failure distinctions. A run ID is not a device boot ID.
- Keep source/session boundaries intact across segments. Bind segment order,
  predecessor identity/integrity and global record offsets; reject gaps,
  duplicates, swaps and foreign segments without stitching a later healthy tail.
- Retain only a bounded entry buffer/current segment state and requested page.
  Segment/catalog metadata lives on disk, not an ever-growing in-memory list.
  Sequential verified scans are acceptable initially; fast time-range indexing
  is a separate checkpoint and must not be claimed by bounded page memory.
- Account for header, entry, linking and finalization bytes before admission.
  Reserve closure overhead. Refuse an undersized policy/oversized entry rather
  than rotate empty segments forever. Segment rotation does not reset total
  disk accounting or delete old history.
- Segment closure is structural, not a source Stop. Final run closure needs a
  producer-bound terminal summary/count/integrity commitment, not a full
  in-memory `RxSessionV2Receipt.records` clone or a caller-invented clean Stop.
  Finalization cannot turn Failed/uncertain source history into clean capture.
- Preserve acknowledged versus submitted/uncertain progress. The first storage
  error latches; no write retry, silent deletion or automatic source Stop.
  Optional trace failure remains separate from source health and mandatory
  command audit under the [measurement policy](../architecture/measurement-run-policy.md).
- Interrupted publication or partial next-segment creation exposes only the
  verified contiguous prefix, with incomplete/damaged status. Sync/read-back
  tests do not establish universal power-loss durability.

Review the exact container/terminal commitment before implementation; this plan
does not settle its byte layout or relax finite-format compatibility rules.

## Acceptance / evidence matrix

| Claim | Focused test and closest invalid case | Still unproven |
| --- | --- | --- |
| Growth is disk-backed, not a larger finite Vec | Generate more than8192 records incrementally across multiple small segments; assert explicit retained-buffer/page bounds and exact ordered reopen | Allocator/RSS and representative-load performance |
| Real producer and reader agree | Roundtrip actual C-produced session evidence through existing admission/typed records, new writer and real reader; preserve raw bytes, clocks, scope and failed terminal state | New firmware or physical timing |
| Boundaries and byte budgets are truthful | Exact-fit, one-byte-over, insufficient closure reserve, oversized entry and total-budget exhaustion; no empty-segment loop or overwrite | Production default sizes and UI controls |
| Recovery cannot fabricate continuity | Inject segment gaps/swaps, foreign identity, corruption and interruption between segment closure/publication; recover verified prefix only | OS/filesystem-wide crash guarantees |
| Finish does not require whole-history memory | Stream summary/commitment validation; mismatched count/digest/source state refuses finalization, and a finalized Failed run remains Failed | Live-owner migration and guarded-audit scaling |

TDD with reusable generator/file fault seams, not a new test framework. One
targeted review owns continuity, bounded memory and terminal-truth risks before
the completed feature gate. Focused tests at checkpoints; one final
`cargo xtask check` at the feature boundary. Today: plan/link checks only.

Plan review2026-10-19: one independent read-only review PASS for chunk/trace/run
accounting, bounded retention, optional-trace versus audit policy and terminal/
recovery truth. No implementation or test PASS is implied. First red test:
pure byte reservation before file creation (exact fit, one byte over and an
undersized policy). Format implementation will still need its final diff review.

## Native integration clarification — 2026-10-20

The user selected **one recording workflow**, not separate receive-only and
control recording modes. PRs#96–#98 provide verified byte policy, storage and
growing RX composition; PR#98 is integrated at`782dc0d`. Their RX-only scope is
an internal verification boundary, not the intended native UI. Follow the
[measurement/recording contract](../architecture/measurement-run-policy.md#one-recording-workflow).

Implementation checkpoints stay small on one bounded integration outcome:

1. Remove whole-history dependence from the guarded source/correlation path
   while preserving pending-command evidence, ordering and explicit permission.
   Reuse the growing optional trace; do not simply attach its worker to the
   finite guarded owner or remove a retention guard without replacement.
2. Compose actual source → optional traffic recorder alongside independent
   required command audit. Verify trace limit/failure does not revoke control,
   required-audit failure still inhibits new commands, and source close/finish
   retain distinct truthful receipts. Keep audit bounds explicit; do not silently
   make them unlimited or weaken mandatory-audit policy.
3. Bind size policy through Settings and the existing native recording workflow.
   No extra receive-only recording panel/mode. Settings edits affect future
   recordings; current capture/transmit permission is unchanged.

Checkpoints1–2 now have the software-only
[guarded growing composition](guarded-growing-recording.md): the same
`start_recorded` API supports growing optional traffic while preserving bounded
required audit and the fixed control cycle. Native callers still select finite
storage at that checkpoint. [Checkpoint3](native-growing-recording.md) now binds
Settings and growing storage in the existing guarded native workflow, including
owned saved inspection. No native-rendering, HIL or soak result is implied.

This is a planning clarification, not implemented native behavior or permission
for physical experiments. Headless software checks can proceed while the user
is remote; native visual/HIL acceptance waits for availability and authorization.

## Following slices — do not fold into L1a

1. **L1b live intake:** remove whole-history retention as a capture stop condition
   through bounded incremental handoff and source summaries; compose actual
   provider → owner → worker → disk. Keep display eviction and diagnostic-prefix
   exhaustion separate from canonical evidence and source failure. RX first;
   guarded control/audit needs its own acceptance, not an implicit migration.
2. **L1c range access/settings:** persisted range index, max segment size,
   stop-versus-linked-next policy and total disk budget; no full-history UI load.
3. **Acceptance:** sustained/burst/slow-writer/fault tests, then separately agreed
   real elapsed-time HIL soak at a named rate/storage budget. Simulating48hours
   of timestamps is not a48-hour hardware or performance test.

First-fault gateway diagnostics remains a useful separate follow-up; an offline
storage tracer does not depend on reproducing that incident. A CAN-only demo
can show ECU → bus/analyser → Cansim → saved/reopened trace. A servo demo adds
separate supply/wiring/actuator acceptance and is not a storage prerequisite.

## Later panel/rest-bus discussion

Proposed direction, not a selected editor implementation: predefined controls
bound to a validated declarative panel description, edited visually or as text.
Buttons invoke named application actions; panels do not own bus timing or raw
transport. Rust-owned deterministic periodic/receive-triggered behavior can
serve both virtual tests and future rest-bus runs through explicit policies.
Custom code is an optional later extension, not required to build a basic panel.
Decide schema/actions, runtime timing, extension isolation and physical authority
before choosing an editor or scripting language. CAPL source compatibility is
not implied. Panel authoring does not block long-running monitor/recording work.

## Resume

Confirm the user-selected L1a boundary and current Git/integration state. Review
the proposed storage contract, then write the first failing multi-segment test.
Do not change finite caps, gateway firmware, UI or hardware as a shortcut.


## Configured recording prerequisite — bounded canonical retention (2026-11-16)

The user authorized continuing software work without HIL changes after PR185.
Base `0f94060`, branch `codex/bounded-virtual-journal`. First deliver the inward
retention prerequisite and its real local-writer composition. This is not yet
continuous configured capture: observations/decisions, worker byte policy and
UI/MCP integration remain explicit follow-ups rather than raising MAX_FRAMES.

The existing canonical journal allocates global sequences independently of its
retained Vec, but recording cursors and finalization compare retained indexes.
Add an explicit identified-coordinator release operation after healthy, caught-up,
zero-pending sink acceptance. Release changes retained memory only: no sequence
reuse, clock movement, TX-ID change, mailbox drain or synthetic bus/loss fact.
Expose appended/released counts. Old callers retain all facts by default.
A lagging passive tap must return history unavailable; an empty retained journal
with prior history is not a new session. Wrong-source, unmanaged, failed,
indeterminate, degraded or pending state must not release evidence.

The local writer exposes this as an explicit drain-and-release operation only
after its existing write/read-back/file-sync path succeeds. Finalization uses
the cumulative append horizon, not retained Vec length. Keep storage layout,
finite callers and writer-failure semantics unchanged. No arbitrary public
journal pruning, extra recorder threads, new dependencies, retries or HIL.
File-per-fact storage remains a tracer and is not a production continuous store.

| Claim / boundary | Evidence and near miss | Non-claim |
| --- | --- | --- |
| Coordinator → canonical retention | Many mixed Classic/FD cycles exceed 1024 while retained facts remain bounded; stable sequences, TX IDs and time | Configured source growth, RSS or throughput |
| Tap → released journal | Lagging tap refuses, new tap cannot start after release; caught-up cursor continues | Multiple independently retained consumers |
| Writer → release → reader | Actual synced facts release, finalize with cumulative count, reopen exact typed facts | Universal crash/power-loss durability |
| Failure preserves evidence | Pending, rejection/uncertainty, foreign source and unmanaged mutation refuse release/finalization as appropriate | Hardware source behavior |

TDD, one bounded review of premature release and false finalization, targeted
core/real-file tests and final `cargo xtask check`. AI/API impact: no new product
capability in this prerequisite; current UI/MCP retain existing finite semantics.
Named gap: R2L configured streaming needs bounded observations/decisions, explicit
storage byte policy and shared operation/status API before claiming continuous
capture. No new user control is hidden behind an internal-only implementation.


Implementation evidence: the core regression sends 1200 mixed Classic/FD frames
and transfers 4801 complete typed facts while the live journal returns to empty
after each accepted batch. Secondary caught-up/stale tap, pending/unmanaged/
foreign/legacy/failure and backpressure-recovery cases are covered. Local
real-file composition first failed at runtime with `UnmanagedFacts` because
finalization counted the retained Vec; after using the lifetime horizon it
reopens every original fact exactly. Writer rejection/uncertainty preserves the
suffix and prevents finalization; missing persisted chunks recover only the
verified unclean prefix. All 21 focused core recording tests and 50 local-store
unit tests pass. Bounded review passed with no P1/P2 finding in premature-release, cursor or
finalization risks. Final `cargo xtask report core` passed: 1086 tests, format/lint and 397
Markdown files; 537390 ms. Receipt:
`target/cansim/validation/1794840124656171000-82203-0/`. The sampled source diff
was unchanged during the gate; only this receipt/handoff text followed. No
native/frontend/HIL gate was selected because their surfaces and default paths
are unchanged.

Before enabling continuous configured runs, the user is choosing whether storage
failure/budget exhaustion pauses virtual execution or stops recording while
execution continues. This choice affects the source/saved-evidence relationship;
there is no HIL dependency. Implement no dependent behavior until answered.
