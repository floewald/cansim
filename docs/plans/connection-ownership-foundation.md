# Connection ownership foundation and stress cases

Updated: 2026-10-10. Branch: `codex/connection-ownership-foundation`.
Base: `7c308943c878b4a4d0245143a263ae5894e2ec76` (PR #9 integrated S1).

## Outcome and limits

S2a establishes inward-owned, bounded connection reservations before S2's
duplex workers. Distinct resolved resources may coexist; one resource cannot
have competing owners. Channels and ECU nodes do not acquire separate readers
of the same underlying serial stream or vendor handle. This is coordination
metadata, not a universal frame, transport, transmitter or authority token.

Current native H1/H2/recorder callers have no trusted alias resolver. They use
an exclusive fallback reservation, preserving their existing protection. Do
not turn entered paths, adapter/channel labels or duplicate USB serial numbers
into unique physical identity. Native multi-adapter selection/worker maps and
shared H2 receive/control/recording remain S2/S4 work, not proof from this slice.

## Ready contract

- Application `ConnectionReservations` is shared by clone within one app
  instance. Its configured capacity is positive and at most 64 active owners;
  each resolved opaque resource key is nonblank, control-free and at most 256
  UTF-8 bytes. These are metadata bounds, not throughput support claims.
- A host resolver supplies the same key for aliases of one underlying resource,
  including aliases across backends where they share a handle. Different
  channel labels never establish different resources. If equivalence cannot
  be resolved reliably, use `ExclusiveFallback`, which conflicts with every
  active reservation. It is intentionally conservative, not discovery.
- Distinct resolved keys may coexist. Duplicate-key refusal happens before
  registry mutation. Capacity refusal does not invalidate existing owners.
- A non-cloneable RAII lease releases only its reservation; failed open/drop of
  one cannot release another. Claim/release are synchronized, with no I/O,
  user callbacks or worker joins under this mutex. Poison fails closed.
- An existing desktop wrapper delegates to this registry with capacity one and
  exclusive fallback. Its public behavior and H2 guardrails stay unchanged.
  S2/S4 will share the registry when replacing those native controllers.
- Independent feeds preserve original typed facts and clocks. A slow view or
  disconnect on connection A cannot consume B's feed/cursor. This demonstrates
  registry/feed composition only, not actual worker scheduling or recording.

## Architecture stress review

| Scenario | Direction / smallest evidence | Pending boundary |
| --- | --- | --- |
| Many ECUs on one CAN network | One connection owner routes typed channel facts; CAN IDs alone do not identify sender ECUs. | ECU attribution needs configured definitions/topology. |
| Two connections, including equal channel numbers | Distinct reservations coexist; duplicate aliases conflict; local feed references/cursors are independent. | Trusted provider/OS alias resolution and native multi-owner maps. |
| Busy channel plus slow UI | Per-endpoint and aggregate queue/cache budgets; bounded batches and fair scheduling. | S2 fake-worker scheduling and D3 measurements, not a lease guarantee. |
| One channel/adapter fails | Endpoint faults stay scoped; a shared transport failure may affect all its channels. Independent owners continue. | S2 injected transport failures; no universal isolation claim. |
| Multiple protocols or clocks | Separate protocol ports/models; retain clock domains and uncertainty. Arrival order is not physical synchronization. | Named future protocol/correlation contracts; no LIN placeholder now. |
| Slow/full disk or interrupted rotation | Writer queue is bounded; explicit failure and recoverable verified prefix; no silent overwrite, guessed CAN loss or transport-lock join. | S3 audit-failure policy, L1 storage/rotation tests. |
| Long trace / detached views | Capture is independent; growing disk index and bounded range queries; memory budget covers all views/connections. | L1 storage, S4 native integration and L2 load/soak. |

## Recording limits and rotation — approved direction, not implemented

Settings must distinguish a maximum **trace segment size** from a **total run
disk budget**. Reaching a segment limit can either stop recording explicitly or
finalize it and continue into a new linked trace, according to the selected
policy. Bind settings at recording Start; later edits affect future runs.

Rotation must retain one run identity, source provenance, ordered segment
numbers and exact boundary references: no duplicate or unexplained missing
facts between segments. It changes files, not adapter connection or authority.
Define whether size includes headers/indexes and reserve finalization overhead;
a maximum smaller than one admissible record must be rejected before capture.
Internal chunk rollover and user-visible trace segmentation are distinct.

A new file still needs free disk space. Total budget exhaustion, disk-full and
writer uncertainty must produce explicit reason/verified-prefix information,
not endless rotation or a clean-completeness claim. Default history is retained.
Rolling deletion/overwrite is a separate, explicitly selected retention policy
requiring its own review; do not add it implicitly. Exact defaults, byte
accounting, linked-container schema, recovery and UI controls are L1 decisions.
Audit sink failure interaction with guarded TX remains the S3 decision gate.

## Evidence and delivery

TDD first: distinct resources, alias duplicate, exclusive fallback in both
orders, capacity/invalid metadata, failed open with another active lease,
concurrent same-resource claims, and two-feed disconnect/slow-reader composition.
Native wrapper regressions must remain intact. No dependency or firmware change.

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Multiple reservations, no competing resource reader | Focused application tests, same resolved key and unresolved fallback refusal | Real alias resolution, OS-wide exclusivity or SDK handle behavior |
| Release/failure cannot free another connection | Failed-open/drop and concurrent claim tests | Actual worker panic/close ordering and process-abort recovery |
| Independent typed feed evidence | Two fake source scopes, foreign cursor, disconnect A while B continues | Background read fairness, recorder durability and synchronized clocks |
| Existing native exclusion retained | Desktop gateway lease and H1 recording regressions | Native windows, physical CAN and multi-device runtime |

One targeted independent read-only review: ownership/alias safety, bounded
metadata, release/concurrency and false multi-device claims; stop at PASS or
actionable findings. Focused tests first; final core gate plus affected desktop
tests, Markdown and whitespace checks once. No frontend or hardware changes.

- [x] Application registry TDD and two-source composition.
- [x] Existing desktop fallback routed through registry.
- [x] Review and final relevant gates.
- [x] Verified checkpoint ready for integration before S2 workers.

Resume: inspect Git and [current-work](current-work.md). Focused command:
`cargo test --locked -p cansim-application --test connection_ownership_contract`.
Then [shared-session S2](shared-live-session.md); do not rebuild S1 or confuse
this ownership component with completed multi-adapter control/recording.

## Software evidence

Six original contract tests failed behaviorally against the scaffold. Eight
contract tests now pass, including concurrent same-resource and fallback versus
resolved claims, exact aggregate capacity, failed-open cleanup, and two-source/
multi-channel feed composition. Two private checks cover owner-label bytes and
fail-closed mutex poison. Targeted independent plan and completed-diff review
PASS, no actionable P1/P2; reviewer independently repeated all ten checks.

Final `cargo xtask check` PASS (format, core Clippy/tests, 138 Markdown files);
`cargo test --locked -p cansim-desktop --offline` PASS (39 tests including shared
lease and recording stop/drop/replacement regressions); whitespace check PASS.
Only documentation receipts follow these code gates. No frontend, firmware,
serial probe, reset, flash, arm or CAN transmission occurred. Real identity
resolution, multi-device native runtime, duplex scheduling, durable recording,
disk/rotation behavior, throughput and HIL remain unproved.

Checkpoint subject: `Add bounded per-resource connection ownership`.
Tested code commit: `f68d0c9f85b32755f4853accc69c5bbfbc3d6537`.
[PR #10](https://github.com/floewald/cansim/pull/10) carries this outcome;
only Markdown receipts follow that code checkpoint. Check actual PR/Git state
before repeating integration or starting S2.
Integrate this branch, then S2's reviewed background worker contract. Do not
silently enable resolved native keys from raw path strings to skip that work.
