# Passive ESP trace foundation

## Outcome and scope

Following the 2026-10-03 roadmap discussion, implement UI-facing services before
selecting the workbench layout. First obtain a reusable short ESP trace without
arming or sending CAN. The existing application physical history, private
snapshot writer and read-only analysis already supply the required boundary;
do not create another recorder or project model.

Checkpoint: extend the finite `receive gateway-h1` CLI with paired optional
`--snapshot PATH --recording-id ID`, and add `inspect physical-snapshot-v1`.
The H1 receive-side capability/event protocol also works with the current H2
gateway image; its control protocol is not invoked. Only the explicitly named
gateway port is opened, and only the capability request is written.

A first saved hardware attempt contained only pre-handshake protocol faults.
The receive path therefore adds at most two retries of the identical capability
request, after 500/1000 ms if no valid report has arrived. Stop retries on a
report, preserve partial decoding/sequence state, retain any faults, and never
retry a CAN/control command. The root cause of a missing reply is not inferred
from these faults; it is tracked separately from capture-file finalization.

The snapshot is exported **after** reception ends and serial is closed. It is
not durable during capture, a continuous recorder, an interchange format,
command-audit export or complete electrical-bus evidence. Crash/read failure
before export produces no promised artifact. Normal expiry with no capability
or frames must say so explicitly, not imply a working CAN bus.

## Acceptance and limits

- Required receive source/duration options remain explicit; snapshot options
  must be paired, non-empty and non-duplicated before opening serial.
- Snapshot capture uses the storage adapter's existing 256-fact bound. On the
  first refused event, stop intake and preserve the accepted prefix with
  `history_exhausted=true`; do not silently truncate, overwrite or claim the
  requested duration was completed. Ordinary receive without export retains
  its existing limit.
- Export/reopen preserves live/fake source, complete typed events, raw bytes,
  device/host time, append order, stream sequence, loss and boot/configuration.
  A pre-existing output directory is refused, never overwritten.
- Read-only CLI inspection supports bounded pages and shows artifact state,
  source retention, preserved typed facts and exact fixture-derived position.
  This never opens a device or grants transmission.
- Expected load is the current low-rate bench (roughly 12 frames/s); a five-
  second run fits. No representative high-rate or unlimited-storage claim.

## Evidence matrix

| Claim | Smallest check | Near miss | Still unproven |
| --- | --- | --- | --- |
| CLI validation before device effects | Parser tests | Missing pair, duplicate/empty values and invalid IDs | Native UI forms |
| Bounded accepted prefix is saved honestly | Receive completion test and live-source application round trip | Overflow marks source exhaustion; existing directory refused | Streaming recorder/backpressure |
| Typed physical evidence survives reopen | Application round-trip equality and CLI rendering tests | Fake source remains fake; retained loss stays explicit | Physical source completeness |
| Actual bench trace can be reopened | Opt-in five-second receive/export and offline inspect | No Arm/TX/reflash; no concurrent serial reader | Native UI operation, command correlation or servo motion |

One focused read-only review covers misleading capture/finalization claims and
accidental physical action. Run focused CLI/application tests first; one final
`cargo xtask check` at the completed feature boundary. Retain a small HIL
summary; full snapshot artifacts/logs stay in ignored `target/cansim/`.

## Checklist and next foundations

- [x] Parser/tests and finite capture snapshot completion.
- [x] Offline physical snapshot inspection/rendering.
- [x] Focused review and passive capture/reopen evidence.
- [x] Final gate; ready for checkpoint commit.

Eleven new deterministic tests cover parser/rendering/binary paths, overflow and
retry budgeting, live-labelled application round trip and receive-only adapter
retry with a fragmented report. Focused tests passed. The review's missing
historical-position summary was repaired with a red-first binary regression
and closed; its narrow follow-up also accepted the capability-only retry.
Actual [saved run evidence](../../hil/fixtures/passive-snapshot-2026-10-03.md)
includes both failed-handshake and successful CAN capture artifacts. Retrying
was not required by the successful hardware run, so its root cause stays open.

Final `cargo xtask check` passed formatting, Clippy, workspace tests and all
96 Markdown documents. An earlier gate found a timestamp-only temporary-path
collision in the newly concurrent round-trip tests; process/atomic attempt
identity and a rapid-allocation regression repaired it. No desktop UI or
firmware changed. The additional final gate was required by the HIL-driven
receive-adapter change and observed test failure, not by documentation edits.

Resume on `codex/passive-esp-trace-snapshot`; the accepted checkpoint is finite
passive snapshot/export and offline analysis, not continuous recording. To
inspect the retained successful run without hardware:

```text
cargo run --quiet --locked -p cansim-cli -- inspect physical-snapshot-v1 \
  --input target/cansim/esp-passive-2026-10-03-02 --limit 256
```

Next define H2d's continuous capture boundary, bounded ingress, lifecycle and
writer-failure evidence; do not reimplement this snapshot codec or start W2 UI.
That next boundary is now implemented as the test-sink-only
[bounded lifecycle checkpoint](physical-recording-lifecycle.md), followed by a
[local incremental writer/reader](incremental-physical-recording.md). Connecting
that writer to passive CLI intake and application analysis remains open.

After this checkpoint: continuous bounded physical recording (H2d), structured
session/readiness/diagnostic summaries (H3a), capability-aware channel bindings
(A1/A2), and raw-linked trace/signal query models. Each gets a separate small
acceptance plan. Project persistence, running virtual actions and rest-bus rules
remain F4/W4/W5 decisions. The W2 layout discussion is deferred until enough of
these foundations can support an honest operator workflow; no universal bus
API, generic physical TX or broad protocol implementation is added here.
