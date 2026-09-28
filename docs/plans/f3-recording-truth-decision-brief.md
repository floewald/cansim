# F3 recording truth decision brief

## Status

**Accepted for the virtual T2 implementation path** after an independent
adversarial review. This is not an implemented durable recorder, public file
format, or physical-capture promise. T2.0 adds a passive, new-session-bound
full-typed-fact tap and inward writer port with explicit append outcomes.
T2.1a adds bounded virtual pre-admission. T2.1b now adds virtual recording
identity/state and protected canonical start, backpressure, write-failure, and
confirmed recorder-persistence-gap facts. It remains an in-memory reference:
durability, public storage, finalization, and replay remain later staged work.

## Outcome

Make a Cansim recording trustworthy for analysis: under healthy operation it
preserves every admitted canonical fact; otherwise it records explicit, bounded
evidence of what it could not persist. It makes source-capture and persistence
limitations visible, while letting the UI fall behind without changing evidence.

```text
session event ingress
  → canonical append-only journal (total sequence)
  → engine-owned bounded recorder coordinator
  → durable-recording adapter
  → passive analysis replay, trace, decoded/UI projections
```

The UI never participates in capture. It may batch, coalesce latest values, or
redraw at 20–60 Hz without changing the recording.

## Scope and non-goals

Included: virtual-first recording semantics; full typed session facts;
ordering, timestamp provenance, queue/overload, health, durable lifecycle,
recovery, and read-only analysis replay.

Deferred: physical-adapter implementation/timestamp claims; ASC, BLF, MF4, or
other public/interchange file format; general retention/indexing; decoder
definition provenance; real-time guarantees; CAN wire timing; and native UI
performance.

The D3 workload's one million `VirtualBusMonitor` observations currently
produce four million canonical virtual transport facts: one each of intent,
acceptance, observation, and completion per successful transmission. This
excludes recording lifecycle and health facts, so it is not necessarily the
final artifact's event count. A recording must preserve the full typed stream,
not merely default trace rows.

## Candidate decisions

### 1. Source of truth and ordering

The live canonical session journal is the source of truth. Its monotonically
increasing, session-local `JournalSequence` is the total replay/query order.
A durable artifact represents either a contiguous prefix of that journal or an
explicitly degraded recording; it retains recording/session identity, schema
version, sequence, typed payload, timestamp/clock/provenance metadata, and
recording-health facts.

Virtual timestamps remain exact virtual nanoseconds. Equal timestamps are
ordered only by `JournalSequence`; no wire-time order is invented. T2's only
capture point is `VirtualBusMonitor`. A future physical adapter must report
timestamp source, resolution, monotonicity and correlation limits, plus source
sequence when available. Its recordings and replay rows must retain and present
capture point, direction, observation strength, local-echo status, and the
deduplication policy. A local TX echo, controller completion, and independent
bus observation are distinct facts; `adapter no loss reported` never means
complete electrical-bus capture. Physical capture remains blocked on F1b.2b's
capture/echo vocabulary and cannot present physical time as virtual time.

Reject recording only frame rows (loses audit/controller/loss facts) and
UI-owned ordering (a slow renderer changes evidence).

### 2. Bounded coordinator and overload

The recorder coordinator owns fixed limits in both event count and bytes. It
is not owned by the panel, chart, or trace query. For T2's controllable virtual
sources it has an **atomic pre-admission boundary**: before a producer invokes a
journal-producing operation, that producer reserves capacity for its declared,
bounded canonical effects and protected health evidence. If it cannot reserve
that capacity, it does not advance virtual time, fixture state, or journal
sequence. D3's operation is one transmission with four transport facts.

The general virtual scheduler may later need a declared per-step journal-fact
budget. T2 does not assume an unbounded arbitrary scheduler step can be safely
admitted after it starts.

| Condition | Candidate behavior |
| --- | --- |
| Controllable virtual source | Apply backpressure at pre-admission before source work advances; T2.1a exposes a coordinator-local throttled state, while T2.1b adds canonical health evidence. Do not fabricate a gap. |
| Future adapter reports ingress loss before Cansim receives a fact | Append typed adapter-loss evidence at its real detection sequence, with source-sequence/time bounds and exact count when known, lower bound when only that is known, otherwise `Unknown`. |
| Cansim has a fact but persistence cannot retain it | Append typed recorder-persistence gap evidence for the sequence/range where possible and mark capture degraded. |
| Writer/disk failure | Preserve the committed-prefix boundary, stop claiming advancing durable capture, and prevent a clean finalization claim. |

Health/error evidence needs a protected path—reserved capacity or a synchronous
fault path. If it cannot be persisted, the artifact remains unfinalized/unclean
and must never receive a complete marker. Every persisted diagnostic payload is
byte-bounded; truncated detail carries an explicit truncation indicator so an
error storm cannot defeat the coordinator's memory limits.

UI lag/coalescing, recorder persistence loss, adapter ingress loss, and unknown
adapter fidelity are separate facts with separate causes.

### 3. Health and loss semantics

Candidate semantic fact families (exact Rust names remain T2 work):

```text
RecordingStarted
RecordingBackpressureChanged
CaptureGap { layer: adapter_ingress | recorder_persistence, cause,
             endpoint/source, exact_count | lower_bound | unknown,
             optional source-sequence/time interval,
             optional affected-journal range only for recorder persistence }
RecordingWriteFailed { committed_through, error_class }
RecordingFinalizationFailed { committed_through, error_class }
RecordingFinished { final_sequence,
                    persistence: complete | degraded | failed | unclean,
                    source_fidelity_summary }
```

Stable error categories include `NoSpace`, `Permission`, `I/O`, `Integrity`,
`Cancelled`, and `Unknown`; diagnostics may additionally retain bounded detail
text plus its truncation indicator.

The future UI must distinguish persistence health (`healthy`, `throttled`,
`degraded`, `failed`, `finalized`) from source fidelity (`virtual deterministic`,
`adapter no loss reported`, `adapter loss reported`, `adapter capability
unknown`) and show the committed-through sequence and writer-reported
commit-protection level. Source fidelity is reported per adapter/capture point
and channel, not only as a global summary. Persistence integrity, recording
completion, and source fidelity are separate labels.

### 4. Durable lifecycle and recovery

```text
Created → Recording → Finalizing → Finalized
                    ↘ Degraded / Failed
crash/interruption → RecoverableUncleanPrefix
```

T2 begins recording with a new virtual session. Mid-session start is deferred:
it needs explicit missing-prehistory semantics. T2's retained in-memory journal
is intentionally suitable only for this virtual reference. It does not make
the global engine lossless or suitable for long live/physical capture; that
requires a later journal retention/streaming admission decision before physical
support.

The candidate durable semantics are versioned append segments with sequence
ranges/integrity checks and a final manifest/commit marker—not a public byte
format. “Committed through N” means preceding records were verified through
`N` at the writer-reported commit-protection level; it must not imply stronger
power-loss protection than the adapter can establish. That level distinguishes,
at minimum, application-buffered, OS-flushed, and filesystem-synced evidence
where the platform can report them. Finalization writes its terminal marker
only after prior segments and health facts are committed at the declared level.

An interrupted artifact may be recovered only as its verified contiguous prefix.
It is visibly unclean, does not claim completion, and never silently fills a
missing tail. Corrupt/truncated segments stop recovery at the last verified
contiguous boundary. A same-filesystem atomic publish may be used where
available, but readers rely on the terminal marker—not filename alone.

A gap fact is appended at its real detection `JournalSequence`. A
recorder-persistence gap is different from an unclean contiguous prefix: a
later persisted health fact can report an omitted canonical-journal interval.
Raw replay remains strictly in persisted `JournalSequence` order and exposes
that range without inventing entries for it. Adapter-ingress loss has no
invented journal range because Cansim never received those frames; it identifies
only the source-sequence/time bounds, count, or uncertainty the adapter
reported. A trace projection may draw a marked source-gap interval between
surrounding observations only when that source evidence supports placement; it
must not imply observed frame order or timestamps. Ordinary trace rows never
silently bridge either kind of gap, and continuation remains visibly degraded.

### 5. Queries, replay, and projections

The existing live observation query remains passive and session-scoped; it is
not a recording API or durable export.

Analysis replay reads a finalized or recovered artifact only. It returns typed
facts in persisted `JournalSequence` order, exposes trace/audit/health lanes,
and surfaces gaps at their recorded positions. Its opaque cursor is scoped to
one recording. It cannot transmit virtually or physically.

Analysis replay is distinct from deterministic fixture re-run. It reads historic
evidence; a re-run generates new behavior. Neither claims that current decoder
configuration is historical recorded truth.

Trace tables page; latest-value views coalesce; charts use bounded projections
with source provenance and visible gaps. Projection delays, filters, or failure
cannot create, remove, or reorder canonical facts.

## T2 staged implementation

1. **T2.0: contract seam.** Add a new-session-bound passive full-typed-fact
   cursor and inward-owned writer port with accepted/rejected/indeterminate
   append outcomes. Keep `CanJournal` in memory; add an append/tap seam rather
   than dumping it. No recording ID/state or health facts exist yet.
2. **T2.1a: bounded virtual pre-admission reference.** Add only a bounded
   coordinator, deterministic pumped test sink, and coordinator-local health
   snapshot, without threads or wall-clock waits. Prove pre-admission leaves
   source state, virtual time, and journal sequence unchanged when capacity is
   unavailable, then preserves the full typed stream after drain. No recording
   identity, canonical health/gap/error fact, or durable-completion claim exists.
3. **T2.1b: recording identity and canonical health facts.** **Implemented for
   the virtual reference.** It records application-supplied identity, ordered
   start/backpressure/write-failure/confirmed-persistence-gap facts, and uses a
   one-fact protected in-memory path. If that path is occupied or cannot append,
   it marks the attempt unclean without making any finalization claim.
   The virtual source does not admit its first managed operation until the
   canonical start fact reaches the selected sink. T2.1b does not prove that
   later drains use the same sink or artifact, and exposes no accepted-prefix,
   durable-commit, or positive-finalization signal. T2.2 must bind artifact
   identity and commit horizon. Unmanaged session facts still make the
   session-aware status check fail closed.
   The reference has no durable writer, commit horizon, final marker, recovery,
   adapter-ingress gap, or physical-source-fidelity claim.
4. **T2.2: private durable tracer.** Add one versioned local-file adapter with
   chunks, integrity checks, commit horizon, terminal-manifest semantics, and
   unclean contiguous-prefix recovery.
5. **T2.3: analysis replay.** Add a bounded, cursor-paged, read-only analysis
   query and prove it preserves typed order/timestamps/raw bytes/health facts.
6. **T2.4: D3 evidence run.** Measure host elapsed time, peak memory, queue
   depth, written bytes, commit latency, and health state. This is evidence,
   not a product performance promise.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Admitted virtual facts retain canonical order through the bounded queue. | Deterministic T2.1a test compares drained full typed facts, including lifecycle entries and equal-time order. | Frame-only output fails because intent/completion are missing. | Durable persistence and physical adapter capture completeness. |
| Virtual saturation is truthful. | Queue-full T2.1a test proves pre-admission leaves source state, virtual time, and journal sequence unchanged, then resumes after drain. | Advancing a source operation after only partially reserving its facts fails. | OS scheduling and sustained writes. |
| Virtual recording health is visible without inventing loss. | T2.1b tests retain ordered start/backpressure/write-failure evidence; a confirmed already-canonical range becomes a typed persistence gap, while pre-admission and indeterminate writes do not fabricate one. | A protected diagnostic path that is occupied makes the attempt unclean rather than silently omitting the fact. | Durable enqueue/drop behavior and exact source-loss counts from every adapter. |
| Disk failure does not yield a false-complete artifact. | Planned fault-injected T2.2 writer records commit protection plus prefix, rejects clean finalization, and recovery is unclean. | Complete terminal marker after writer failure fails. | Power-loss semantics on every filesystem. |
| UI is not capture. | Slow/absent query-projection test leaves persisted stream identical. | A required UI callback to drain/write fails. | Native rendering rate. |
| D3 is structurally supported. | Deterministic T2.4 run verifies four million typed facts for D3 and stable replay order. | Counting receiver deliveries or only trace rows fails. | Measured rate and storage footprint. |

## Questions for the decision review

1. Does T2 begin only with new virtual sessions, as recommended, or must it
   support mid-session start now?
2. After physical persistence loss/failure exists in a future adapter, should
   capture continue only while it can write health evidence, or immediately
   stop? Recommendation: continue only while explicit health evidence remains
   possible; otherwise stop and report failure.
3. Should durability flush cadence be every segment, periodic, or a user-selectable
   high-integrity mode? Recommendation: make commit horizon observable, then
   choose a default from T2 measurement.
4. How much live in-memory history remains after durable recording? Defer this
   retention/query choice; T2 must not imply the current unbounded journal is
   sufficient for long captures.
5. Which interchange target matters first: private analysis container, ASC
   export, BLF, or MF4? Do not decide without an approved workflow/fixture.
