# T2.3 read-only analysis replay

## Implementation status

Implemented as the private-v1 reader tracer bullet: validation and typed
reconstruction remain in `cansim-recording-local`; `cansim-application` owns
the scoped cursor and presentation-neutral page; `cansim-cli` renders a single
page through `inspect recording-v1`. The acceptance tests below cover bounded
order preservation, semantic Classic/FD evidence, limits, foreign cursors,
out-of-horizon requests, and post-open artifact changes. It remains inspection
only, not replay-as-simulation.

## Outcome

Open one existing private local v1 recording artifact and return its persisted
CAN facts in bounded pages. The result is historical evidence: exact typed
facts in persisted `JournalSequence` order, with their virtual timestamps, raw
CAN identity/bytes, transport lifecycle, provenance, and recording-health
facts intact.

An artifact may be either cleanly finalized or a recovered unclean verified
contiguous prefix. Analysis replay reads it; it never re-runs a fixture or
causes a CAN transmission.

## Scope and non-goals

Included:

- One read-only query path for the current private local v1 directory.
- Clean-finalized and recovered-unclean-prefix disposition in every result.
- A bounded, opaque cursor page API and a small CLI inspector that renders its
  application-owned result.
- Semantic decoding of every current typed fact family: recording start,
  backpressure, write failure, persistence gap, transmit intent/acceptance/
  rejection/completion, and frame observation.

Not included:

- Re-running a virtual fixture, scheduling facts, mutating a session, or any
  virtual/physical transmit.
- Artifact writes, repair, gap synthesis, indexing, batching, D3 measurement,
  signal decoding, desktop UI wiring, hardware capture, or threads.
- ASC, BLF, MF4, ARXML, DBC, or any public/interchange format commitment.
- Cursor persistence across process restarts or a general storage plugin API.

## Architecture

```text
private local directory
        ↓ validate private bytes in its owning adapter
cansim-recording-local reader
        ↓ immutable historical typed facts
cansim-application analysis service + opaque cursor
        ↓ presentation-only page/report
cansim-cli inspector
```

### Historical facts and decoding

`cansim-core` gains one immutable historical-fact value (provisionally named
`RecordedCanFact`) containing a `JournalSequence`, `VirtualInstant`, and
`CanJournalPayload`. It is deliberately distinct from a live
`CanJournalEntry`: it does not belong to a mutable in-memory journal and has no
transport, scheduler, or mutation capability. Core owns this protocol meaning,
not filesystem bytes.

`cansim-recording-local` remains the single authoritative decoder for its
private v1 header, chunks, and manifest. Its existing byte validation is
refactored so recovery and analysis use the same path; the adapter does not
expose `StoredEntry`, chunk layout, or format tags. After validating magic,
version, CRC, header identity, chunk identity, embedded sequence, and each
payload's wire fields, it constructs a `RecordedCanFact` through normal core
CAN constructors.

Every recording-health payload's `RecordingId` must equal the header identity.
The decoder likewise validates all frame forms, identifier format/value,
Classic/FD DLC and payload rules, FD flags, capture point, origin, provenance,
completion/rejection evidence, and payload tag. Invalid semantics are an
artifact error, never a best-effort row. This preserves the distinction between
an extended and standard identifier with the same numeric value.

### Artifact status and gaps

Opening validates enough of the directory to establish exactly one of these
snapshots:

- `Finalized`: header, contiguous chunks, and terminal manifest agree on
  identity, profile, count, and final sequence.
- `RecoverableUncleanPrefix`: only facts through the verified contiguous
  horizon are visible, with the unclean disposition and horizon reported.

A corrupt, missing, out-of-sequence, identity-mismatched, or post-open-changed
required chunk stops the read with an error; a reader never skips ahead.
For a clean snapshot, a page also rechecks terminal-manifest consistency before
reporting that it remains finalized. A later change therefore fails closed
instead of retaining a stale clean claim.

`RecordingPersistenceGap` is returned exactly like every other persisted fact,
at its real journal sequence. An unclean prefix does **not** create a synthetic
gap or placeholder for its missing tail: it reports only the verified facts and
the unclean horizon.

### Page and cursor boundary

The local adapter supplies bounded decoded pages; `cansim-application` owns
the analysis service, the opaque cursor it gives to callers, and any
application-facing result/report. The CLI only parses an inspect request and
renders that result. It neither reads private bytes directly nor owns a cursor.

A request has a strict limit (proposed `1..=256`) and returns facts, an opaque
next cursor, `has_more`, artifact identity, and snapshot disposition. The
adapter holds no full fact vector: it resolves only the requested named
one-fact chunks and validates each before returning it. The one initial
recovery scan may inspect the current prefix to establish its horizon, but it
retains metadata rather than historic facts.

A cursor is bound to one opened artifact snapshot by a private scope token,
not merely by `RecordingId` (which is application supplied and not globally
unique). A cursor from another artifact or reader, one beyond the snapshot
horizon, or one invalidated by an artifact change is rejected. Cursors are
in-process opaque values; this slice makes no cross-restart continuation claim.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| A finalized artifact pages all persisted facts in exact order and preserves semantic CAN evidence. | Direct local-reader contract records Classic, CAN FD, lifecycle, provenance, and timestamps; it compares multi-page facts with the original journal projected to `RecordedCanFact`. | Standard `0x100` versus extended `0x100`, or altered FD flag/DLC, must remain distinct or reject as malformed. | Fixture re-run, ECU behavior, and UI rendering. |
| Recording health remains analysis evidence, not a hidden side channel. | A persistable recording-start/backpressure/write-failure/persistence-gap scenario returns each typed family in journal order and verifies its ID matches the artifact header. | A health fact whose recording ID differs from the header rejects the artifact. | Adapter-ingress loss and physical-source fidelity. |
| An unclean artifact is useful but never falsely complete. | Missing/corrupt tail opens only the verified prefix and labels it unclean. | Querying past its verified horizon fails; no placeholder or synthetic gap is returned. | Universal crash/power-loss behavior. |
| Paging is bounded and scoped correctly. | One-row traversal equals a larger-page traversal; limits and `has_more` are deterministic. | Zero/oversized, foreign-reader, same-ID-other-artifact, and out-of-horizon cursors reject. | D3 throughput, indexes, and long-recording storage efficiency. |
| A changed artifact cannot retain an old clean claim. | Corrupt a requested chunk or finalized manifest after open; the next page errors. | Skipping the bad sequence and returning a later fact fails. | Hostile-filesystem and adversarial race hardening. |
| The CLI is presentation-only. | Parser/rendering test exercises a completed application inspection page. | CLI must not create output paths, invoke a transport, or reconstruct private chunks itself. | Desktop trace/chart integration. |

## Verification

- Focused `cansim-recording-local` reader contract tests for the matrix.
- Application service and CLI parser/rendering tests.
- `cargo fmt --check`
- `cargo check --workspace`
- `cargo test -p cansim-desktop`
- `cargo xtask check`
- `git diff --check`

## Follow-on boundary

T2.3 makes local historical evidence queryable. A later UI slice may project
these pages into a trace table/chart, while replay-as-simulation remains a
separate F2b.2 decision: reading an old artifact must never be confused with
creating a new deterministic run.
