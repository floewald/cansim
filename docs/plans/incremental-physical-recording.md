# Incremental physical recording: local writer checkpoint

## Scope and decision

Implement the existing physical recording sink in the local-filesystem adapter,
plus a bounded offline reader. No serial, application/UI wiring, CAN action,
firmware change or repository visibility/license change in this checkpoint.

Snapshot-v1 declares its final intended count before writing and remains
unchanged. A separately discriminated private `physical-stream-v1` container
records an unknown-length arrival stream, reusing snapshot-v1's typed chunk
codec rather than duplicating event serialization. Its fixed header binds the
recording ID and fake/live source; a chained-integrity final manifest binds that
header and every acknowledged chunk. A pending marker blocks clean recovery
until explicit finalization succeeds. Local append sequence starts at one.

This is a low-rate tracer bullet: at most 4096 facts per artifact, one
create-new/read-back/file-sync per fact, no worker thread or throughput claim.
The writer holds counters and integrity state, not an in-memory recording copy.
The offline reader retains at most 4096 bounded facts; page size remains 1–256.
Only brand-new directories are accepted. Validation/refusal cannot overwrite
another artifact. Append and finish failures latch the writer; uncertain I/O
is never retried. Drop does not finalize. File sync is not a universal power-loss
or directory-entry persistence guarantee.

## Acceptance and recovery

- The owned sink preserves full raw typed evidence, source label, both clocks,
  boot/configuration and local append order; coordinator integration is tested.
- Before finish, reopening sees only the CRC-valid contiguous prefix and reports
  unclean. Missing/truncated/corrupt/swapped/foreign chunks never become clean.
- Clean completion requires all present chunks to form a contiguous prefix,
  matching header/context/count/integrity in the manifest, and no pending marker.
  An empty explicitly finalized artifact is valid but proves no bus traffic.
- Reader file sizes and directory entries are bounded, including malformed input;
  stop at the first invalid chunk, never splice later facts over a gap.
- Context, sequence, source, capacity and finish-count validation precede writes.
  Existing output, storage faults and wrong-order calls cannot report success.
- Recovery describes artifact structure only. It cannot recover the in-memory
  cause of interruption or establish electrical completeness. Durable health
  evidence, serial-to-disk admission, larger artifacts and UI controls remain open.

## Evidence matrix

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Incremental facts survive before finish | Reader opens between appends and after drop | Pending artifact stays unclean | Actual process kill or power loss |
| Typed evidence reaches disk unchanged | Full-fact round trip through coordinator | Fake/live and foreign scope/context | Real ESP capture integration |
| Recovery never hides broken history | Truncation, missing/swapped chunks and trailing-chunk tests | Valid later chunk cannot bridge missing fact | Hostile concurrent filesystem edits |
| Completion is explicit and integrity-bound | Stop/drain/finish round trip and empty completion | Pending marker, bad manifest/count, writer fault | High-rate performance, directory sync |
| Old snapshot behavior stays intact | Existing recording-local tests | Stream header not accepted as snapshot header | Interchange-format compatibility |

One read-only review checks recovery truth, replay after I/O uncertainty and
format/dependency boundaries. Use red-first tests, then recording-local and
physical tests, targeted lint, docs and diff checks. Full workspace gate belongs
to the completed capture integration boundary, not each internal checkpoint.

## Progress / handoff

- [x] Red-first writer/recovery tests.
- [x] Incremental sink and bounded immutable reader.
- [x] Focused review, verification and docs; ready for checkpoint commit.

The initial contract tests failed compilation on missing stream writer/reader
types before implementation. Fourteen integration tests and two unit tests now
pass, alongside all existing recording-local tests (38 tests total). Tests use
real temporary filesystem artifacts and deterministic fault/refusal inputs,
not the connected ESPs. They prove between-append/drop recovery, typed Classic
and maximum-payload FD preservation, source loss, source/ID/sequence guards,
explicit finish, failed append/finalization, missing/damaged/swapped chunks,
valid wrong-count manifests, unexpected tails, bounded file/directory input and
the artifact-limit pre-write guard. Actual process termination, disk-full or
sync-failure injection, power loss and representative throughput remain unproved.

The single focused adversarial review passed the plan, core diff and
supplementary evidence with no findings. Verification passed recording-local
and physical-crate tests, recording-local all-target Clippy with warnings denied,
formatting and whitespace checks, and validation of 98 Markdown files. Existing
snapshot and virtual recording tests still pass. No full workspace gate was run
at this internal checkpoint; capture integration is the next feature boundary.

Branch: `codex/incremental-physical-recording`.
Focused command: `cargo test --locked -p cansim-recording-local --test physical_stream_recording`.
Follow-on: [application analysis and finite passive CLI intake](passive-stream-capture.md)
use this sink, followed by opt-in ESP recording/reopen evidence. Do not restart
snapshot or UI work.
