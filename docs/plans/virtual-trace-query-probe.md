# Virtual trace-query probe

## Status

Implemented as the small bridge after the completed `motor-v1` tracer. It is
**T1.4**, not a claim that T2 recording/replay, T4 desktop rendering, or M1's
complete trace workflow is implemented.

## Problem

The current `run_motor_demo()` application operation owns a fixed one-second
scenario and projects only known motor frame observations. That is right for a
small learning demo, but it is not a reusable trace boundary: unfamiliar raw
traffic makes its closed projection fail, and the caller must consume the full
report at once. The default trace lane must deliberately expose observations,
while the canonical journal continues to preserve lifecycle facts separately.

The canonical `CanJournal` is intentionally an append-only in-memory history,
not a recorder. This probe must not disguise that limitation by writing it to a
file or by presenting a UI as the capture source.

## Goal

Provide a virtual-only, fixture-scoped application query that returns bounded
pages of raw `motor-v1` observations from the canonical journal in stable
append order. The query is intentionally an observation lane, not a general
journal export: a future UI can use it without owning virtual time or reaching
directly into journal storage, while a recorder continues to consume canonical
facts through a separately designed F3/T2 boundary.

```text
virtual motor scenario
        ↓ canonical append-only journal
application-owned bounded observation query
        ↓ cloned, immutable page of raw evidence plus fixture enrichment
future trace CLI / desktop trace probe

canonical journal → future recorder through a separately designed F3/T2 path
```

## Included

- A read-only query with an exclusive stable journal-sequence cursor and a
  bounded page limit.
- Raw `CanFrameObserved` facts cloned from the canonical journal, with their
  source sequence and virtual timestamp. Fixture-local decoding is optional
  enrichment, not a condition for visibility. Unknown or malformed-for-motor
  traffic stays visible as raw evidence; querying it must not fail because
  fixture decoding would fail.
- Page metadata sufficient for a polling client: current journal head, whether
  more raw observations existed at the query snapshot, and the cursor for the
  returned page.
- Deterministic contract tests. The fixed closed demo remains a separate
  tutorial projection; it is not promoted into a general trace service.

## Explicitly excluded

- Disk recording, replay, recorder health, loss/gap events, retention, or
  finalization. Those remain F3 followed by T2.
- A lifecycle/audit-lane query or a general canonical-journal export. The
  journal preserves those facts, but exposing them is an explicit later
  application/recording contract rather than an accidental side effect of a
  trace-table probe.
- UI push subscriptions, threads, desktop-shell selection, or a performance
  claim. T4 needs the D3 workload profile.
- Generic fixture/plugin/session abstraction, workspace configuration, DBC or
  ARXML decoding, hardware adapters, ESP32 gateway work, automation API,
  faults, LIN, and CAN wire/arbitration modelling.

## Contract

`after` is an **exclusive** opaque cursor derived from an observation's source
`JournalSequence`. A page contains at most the requested valid limit, in
canonical append order. It returns the last observation sequence as the next
cursor, plus the all-event journal head and `has_more` state observed by that
read. The head may be later than the final returned observation because
lifecycle facts deliberately remain outside the default trace lane.

The query is passive: it must not change the virtual clock, scheduler,
receiver mailboxes, motor state, or journal. A page limit is validated before
the query is created. The opaque cursor is valid only for continued reads of
the same source scenario; it is not a general cross-session identifier.

## Acceptance criteria

1. Paging a finished one-second motor run returns every raw frame observation
   exactly once in source journal-sequence order, with no gaps or duplicates.
2. A query preserves raw CAN evidence and does not reduce the history to known
   motor messages or fail when fixture decoding cannot understand a frame.
3. Unknown and malformed-for-motor observed frames remain readable raw facts.
   An extended identifier with the same numeric value as a standard motor ID
   is unrelated traffic (`Other`), not a malformed motor message.
4. Repeating a query, omitting a reader, or using small pages does not alter
   the same scenario's state or journal.
5. Identical runs produce equal page content and cursor progression.
6. Invalid page-size requests are explicit and cursor continuation is
   deterministic.
7. Tests use no wall-clock waits, filesystem recording, UI, or hardware.

## Follow-on decision path

```text
T1.4 trace query
    → D3 workload card + F3 recording-truth decision
        → T2 virtual recorder / analysis-replay load probe
            → T4 measured desktop trace-rendering probe
```

Analysis replay remains a read-only view of recorded evidence. It is distinct
from deterministic scenario re-run, which needs the still-open F2b.2 seed and
replay semantics, and from physical replay/transmission, which is forbidden by
default and separately safety-gated.
