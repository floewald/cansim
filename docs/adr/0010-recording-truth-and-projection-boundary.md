# ADR 0010: Recording truth and projection boundary

## Status

Accepted for the virtual T2 implementation path.

## Context

Cansim must support trace analysis without letting a slow UI, a recorder
failure, or a future adapter's unknown capture fidelity look like complete bus
evidence. The virtual transport's one default trace observation is only one of
several canonical facts produced by a successful transmission.

## Decision

The canonical typed session journal is the live fact source. Recording consumes
the complete typed stream in `JournalSequence` append order, not only
`FrameObserved` rows. Analysis replay is read-only and returns persisted typed
facts in that order; it never transmits.

The engine owns a bounded recorder coordinator before durable persistence. For
controllable virtual work, a future coordinator pre-admits a declared bounded
journal-fact operation before virtual time, fixture state, or journal sequence
advances. The UI is only a projection consumer and never controls capture.

Capture health distinguishes persistence integrity, recording completion, and
source fidelity per capture point/channel. A gap fact has its own real journal
sequence at detection. Recorder-persistence gaps may identify missing journal
ranges; adapter-ingress loss identifies only source evidence and never invents
journal history. A local echo, controller result, and bus observation remain
distinct evidence.

A clean artifact requires a final marker after prior records have been verified
at a writer-reported commit-protection level. Interrupted artifacts are only
recoverable as unclean verified prefixes. This specifies semantics, not a
public file encoding or a universal power-loss guarantee.

## Consequences

- Recorder adapters implement an inward-owned writer port; T2 remains virtual
  only and does not make the current in-memory journal suitable for long live
  capture.
- T2.0 establishes the full-typed-fact tap. T2.1a adds bounded virtual
  pre-admission. T2.1b now adds one application-supplied recording identity,
  protected in-memory start/backpressure/write-failure/persistence-gap facts.
  A protected-path failure or unmanaged live-session fact makes the attempt
  unclean. T2.1b does not establish sink/artifact continuity, durable commit,
  finalization, or source-fidelity claims. T2.2 now binds one managed virtual
  attempt to a private local artifact and reports only its writer's
  `file-sync-all-succeeded` horizon or an unclean verified prefix; it is not a
  public format or universal power-loss guarantee. T2.3 owns analysis replay;
  T2.4 owns D3 measurement.
- Trace tables, latest values, and charts are disposable projections. They may
  batch/coalesce/downsample but must retain source provenance and visible gaps.
- Physical capture remains blocked on F1b.2b's capability, timestamp, echo,
  and loss vocabulary. An `adapter no loss reported` state never means a complete
  electrical-bus capture.

## Revisit trigger

Revisit when T2 evidence cannot maintain explicit gap/health truth under the
D3 workload, or when a physical adapter requires capture/timestamp semantics
the typed journal cannot express.
