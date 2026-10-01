# H1.2b physical snapshot recording tracer

**Status:** Implemented private, fake-source snapshot tracer. The feature is
host-tested only; it has no live adapter, serial, hardware, or transmit claim.

## Outcome

Save and reopen one bounded H1.2a physical-history **snapshot** through a new,
private physical format. It preserves every accepted typed physical fact, its
source descriptor, independent timestamps, local append sequence, and whether
the source history had already exhausted its fixed retention bound.

This prepares physical trace/chart recording analysis for the fixed Motor Bench
without pretending to be a live capture recorder or serial adapter.

## Crucial truth boundary

Two states remain independent:

1. **Artifact disposition:** finalized versus verified unclean prefix.
2. **Source retention:** no retained-history refusal observed versus source
   history exhausted before the snapshot.

A finalized file can faithfully contain a truncated source prefix. Neither
state establishes complete electrical-bus capture.

## Scope

Included:

- Immutable export of the currently accepted H1.2a prefix to a new directory.
- Private physical header, one typed fact per integrity-protected chunk,
  pending-finalization marker, and terminal manifest.
- Read-only reopen into an immutable bounded snapshot with fresh analysis
  cursors and the same fixture-specific motor projection.
- Exact persistence of all current `PhysicalGatewayEvent` variants, including
  host-only faults and their absent gateway metadata.
- Conservative corrupt/missing/invalid recovery as a verified contiguous
  prefix; visible source-exhaustion state stays intact.

Not included:

- Live recorder coordination, ingestion backpressure, serial, firmware,
  hardware, arming, sending, audit, or HIL.
- Clock synchronization, lossless/high-rate capture, replay-as-simulation,
  repair, indexing, encryption/signing, public/Vector format, or generic
  recording framework.

## Architecture

```text
application PhysicalSessionInspection (accepted immutable prefix)
       ↓ typed physical history DTO, no virtual conversion
recording-local physical snapshot adapter
       ↓ private physical header/chunks/manifest
application PhysicalRecordingAnalysis (read-only pages + projection)
       ↓
implemented H1.3 fake-source UI tracer
```

Shared physical-history DTOs/source identity move inward to `cansim-physical`;
application re-exports them. `cansim-recording-local` may depend on physical
contracts but never on application. Existing virtual recording types, virtual
timestamps, profiles, and coordinator remain unchanged.

## Private v1 semantics

- A new target directory only; never overwrite an existing one.
- Distinct physical magic/version (`physical_header.v1`, chunks, manifest),
  never a `VirtualCaptureProfile` or virtual timestamp substitute.
- Header binds recording ID, fake-only selected source, intended fact count,
  and source-exhausted flag.
- Each chunk binds its recording ID, application append sequence, tagged typed
  event, and CRC-32C. The reader validates the ID against the already validated
  header before it can expose that fact. Encode every supported variant
  explicitly; no `Debug` text or frame-only fallback.
- The manifest repeats/binds header identity, final sequence/count, source
  exhaustion state, and integrity value. It appears only after all intended
  artifacts were read back, verified, and `sync_all()` completed. Use the
  existing pending marker semantics so an interrupted finalization cannot look
  clean.
- The reader bounds lengths/counts before allocating, validates the complete
  prefix once at open, and serves immutable in-memory pages thereafter.

The only named writer protection level is local `file-sync-all-succeeded`; it
is not a universal power-loss or tamper-proof guarantee.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Typed physical facts survive exactly. | Exhaustive variant round trip includes a pre-handshake host fault and unknown TX outcome. | Host-only metadata cannot gain device fields during decode. | Hardware source fidelity. |
| Source and clocks retain their identity. | A fake-source header and rebooted device time round-trip with independent host/device values and chart segments. | Recomputed-CRC foreign adapter/channel chunk is rejected. | Clock synchronization. |
| Decoding remains a projection. | Exact status creates a sample after reopen while raw event stays accessible. | Extended same-number ID or malformed status remains raw-only. | DBC/ARXML interpretation. |
| Source truncation stays visible. | Full history then refusal, save/reopen: finalized artifact reports source exhausted and current projection unavailable. | Finalized file cannot display its prefix as complete/live. | Live capture overflow policy. |
| Recovery is conservative. | Corrupt/missing middle chunk with a later valid chunk yields only prior contiguous facts. | A valid equal-sequence chunk copied from a different recording is rejected by its chunk recording ID; no gateway loss count/event is fabricated. | Every filesystem/power-loss mode. |
| Artifact completion is honest. | Pending marker, missing/corrupt manifest, or mismatched terminal count are unclean. | A clean marker after failed write is impossible. | Durable hardware capture. |
| Analysis is bounded and passive. | Foreign cursor and invalid page limits reject; artifact mutation after open cannot change pages. | Open/page has no send/arm/serial capability. | Native UI throughput. |

## Verification

- Focused physical adapter/application tests for the matrix.
- `cargo fmt --check`, focused crate tests, `cargo xtask check`, and
  `git diff --check`.
- One targeted completed-diff review with the named risk: **can a partial,
  fake, or source-truncated recording accidentally look like complete hardware
  evidence?**
