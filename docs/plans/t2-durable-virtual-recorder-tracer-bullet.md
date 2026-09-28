# T2.2 durable virtual recorder tracer bullet

## Outcome

Add one private, local-filesystem recording adapter for a newly created virtual
CAN session. It owns one `VirtualRecordingCoordinator` and one writer for the
life of the recording attempt, persists every typed canonical journal fact in
order, and can later report either a clean finalized recording or an unclean
verified contiguous prefix.

This is the first durable evidence path for a small managed virtual Classic +
CAN-FD scenario. The existing motor fixture owns its session and emits
scheduled direct transport facts, so recording-aware motor scheduling is a
separate slice. T2.2 is not a replay API or a public interchange format.

## Scope and non-goals

Included:

- A new outer `cansim-recording-local` adapter crate depending on `cansim-core`.
- A caller-provided, new empty recording directory; existing paths are rejected
  and never overwritten.
- A versioned private v1 header with the application-supplied `RecordingId` and
  virtual capture profile.
- One typed journal entry per integrity-protected chunk, in exact
  `JournalSequence` order.
- A writer-reported commit horizon named `file-sync-all-succeeded` only after
  that entry's file has successfully completed `sync_all()`.
- A terminal manifest only for a healthy, caught-up, fully committed attempt.
- Metadata-only recovery that distinguishes `Finalized` from an unclean,
  verified contiguous prefix.

Not included:

- Reading facts for analysis, replay, query paging, or UI rendering (T2.3).
- ASC, BLF, MF4, ARXML, DBC, or any Vector-compatible/public file format.
- Hardware/ESP32 capture, physical timestamp fidelity, threads, scheduler-wide
  admission, D3 throughput measurement, signing, encryption, or a general
  storage plugin system.
- A universal filesystem or power-loss guarantee. `sync_all()` is explicitly a
  writer-reported local commit-protection level, not a claim about every storage
  stack or directory-entry persistence.

## Design

```text
application-created recording attempt
        ├── owns the live VirtualCanSession and recording intent
        └── composes LocalVirtualRecording
                    ├── owns one coordinator + one local writer
                    └── persists complete typed facts
                              ↓
              private recording directory: header / chunks / terminal manifest
```

The wrapper is the only T2.2 route for a managed transmit and drain. This
binds one recording attempt to one writer object without making `cansim-core`
depend on filesystems or letting the adapter own an application session.
Direct mutation of the session remains detectable by the coordinator's
session-aware integrity check and prevents finalization.

### Private v1 layout

The directory contains a header, a `chunks/` directory, a temporary
`finalization.pending.v1` marker while finalization is in progress, and
optionally a terminal manifest. Chunk names use their single canonical sequence; a chunk
contains its format marker, recording identity, one typed entry, length, and
CRC-32C. The exact bytes are Cansim-owned and undocumented as an interchange
contract. Initial one-entry chunks prioritize a simple verified-prefix proof;
batch segments are deferred until T2.4 produces workload evidence.

The writer writes, verifies, and calls `sync_all()` on the header before it
accepts the canonical `RecordingStarted` chunk. This is the same per-file
writer protection level used for chunks and the terminal manifest, not a
directory-entry or universal power-loss guarantee.

The finalization-pending marker is written, verified, and `sync_all()`'d before
the manifest write. Recovery treats any remaining pending marker as unclean,
including a manifest that otherwise parses. The terminal manifest is integrity-protected and names the recording identity,
the exact final committed sequence, and fact count. It is created only after
all prior chunks have verified and the writer reports `file-sync-all-succeeded`.
The writer then verifies and calls `sync_all()` on the manifest itself before
returning `Finalized`; this still makes no parent-directory or universal
power-loss claim.

### Failure and recovery semantics

- An append failure prevents advancing the writer's committed horizon and
  prevents clean finalization.
- A missing, malformed, or checksum-failing chunk ends recovery at the prior
  verified contiguous sequence. Recovery reports `RecoverableUncleanPrefix`.
- A missing, corrupt, or inconsistent terminal manifest never looks finalized.
  A remaining finalization-pending marker likewise never looks finalized.
- A valid finalized result requires agreement among the header identity/version,
  each chunk identity, exact contiguous sequences from the first expected
  fact, and the manifest's final sequence and fact count. A skipped middle
  chunk, an earlier manifest sequence despite later chunks, or a count mismatch
  is recoverable at most as an unclean prefix.
- A recording with T2.1b degraded, failed, unclean, pending, or unmanaged
  session state cannot receive a terminal manifest in this slice.
- A recovered prefix is metadata only. T2.2 does not expose it as replayable
  facts; T2.3 owns that read-only behavior.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| A clean virtual recording is verifiable. | A direct managed scenario records recording-start plus Classic and CAN-FD transport facts; recovery reports `Finalized` through the live journal's final sequence. | Finalize with a pending fact is rejected. | Analysis replay/query semantics and recording-aware motor scheduling. |
| The full typed stream, not frame rows alone, reaches storage in order. | A private test-only inspection helper decodes every stored entry and asserts semantic equality, including Classic/FD identifier format, payload/DLC/flags, timestamp/provenance, transmit IDs, and health payloads. | A frame-only fixture fails the full-entry equality assertion. | Public format compatibility. |
| Accidental corruption is visible. | Corrupt or truncate a chunk; recovery stops before it and reports an unclean prefix. | Missing-middle chunk or corrupt/inconsistent terminal manifest is never `Finalized`. | Every filesystem/power-loss failure mode. |
| A writer fault cannot yield a clean artifact. | A local test-only file-operation fault denies finalization; recovery is unclean. | Attempt to write a final marker after injected failure fails. | Sustained D3 rate, memory, and disk footprint. |
| One attempt owns one local writer/artifact. | The wrapper has no public sink substitution path; direct unmanaged session facts deny finalization. | Replacing a generic sink is impossible through the T2.2 wrapper API. | General recorder/admission orchestration. |

## Verification

- New deterministic adapter contract tests for the matrix above, using a
  small direct managed virtual session with one Classic and one CAN-FD frame.
- `cargo fmt --check`
- `cargo check --workspace`
- `cargo test -p cansim-desktop`
- `cargo xtask check`
- `git diff --check`

## Decisions for this tracer bullet

1. **Granularity:** one fact per chunk until T2.4 measures a justified batch
   design.
2. **Integrity:** CRC-32C detects accidental corruption only; it is not a
   security or tamper-resistance feature.
3. **Finalization:** only a healthy, fully committed attempt finalizes. A
   recording with explicit gap/error evidence remains recoverable but unclean.
4. **Failure injection:** use a private file-operation seam inside this adapter
   test module; do not create a repository-wide testing framework.
