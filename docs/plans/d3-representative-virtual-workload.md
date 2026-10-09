# D3 representative virtual workload

## Status

Approved initial profile for a virtual tracer bullet. It is a deliberately
synthetic engineering workload, not a statement that every vehicle network
has this shape. Real, non-confidential project data may revise it before a
release performance commitment.

## Outcome

Give F3 recording truth, T2 recording/replay, and T4 desktop rendering one
common, deterministic workload. It must exercise both high event rates and
larger CAN-FD payloads without making the motor fixture, a physical adapter,
or a UI the source of performance truth.

## Workload dimensions

Classic CAN versus CAN FD is not itself the sizing rule. Each profile declares:

```text
frame rate + payload bytes/s + channels + burst shape
           + decode/projection work + requested trace experience
```

A future physical adapter may batch delivery or lose data before Cansim sees
it. Its capability/health contract must therefore state timestamp provenance,
queue/loss evidence, and channel state; Cansim must not infer capture fidelity
from configured bus bitrates alone.

## Initial virtual profile

| Phase | Channels | Traffic | Purpose |
| --- | ---: | --- | --- |
| Steady state | 2 Classic CAN + 1 CAN FD | 1,000 Classic frames/s plus 500 FD frames/s total | Exercising event processing and varied payload sizes. |
| Classic mix | 2 Classic CAN | 500 observations/s per channel; 8-byte Classic-data payloads | Defining the Classic byte rate without remote-frame semantics. |
| FD mix | 1 CAN FD | 500 observations/s, equal deterministic rotation through 8, 16, 32, and 64-byte BRS-on, error-active payloads | Exercising selected representative FD payload lengths and flags. |
| Duration | all | 10 virtual minutes | 900,000 raw frame observations before the burst. |
| Burst | all | 10,000 frames/s aggregate for 10 virtual seconds: 5,000 / 2,500 / 2,500 Classic-A / Classic-B / FD | Applying a repeatable pressure profile for later recorder and UI probes. |

Within each virtual second, the generator must produce the exact declared
channel counts and a stable channel/sequence interleaving. The FD rotation
continues through the burst; the two Classic channels keep their eight-byte
payloads. The profile has **1,000,000 successful `VirtualBusMonitor` frame
observations** in total, not receiver-mailbox deliveries or transmit lifecycle
facts. Its byte volume is an input to measurements, not a predeclared storage
estimate: the final recorder format, per-event metadata, indexes, compression,
and decoding choices do not exist yet.

## Complete CAN identity and schedule

Each stream is CAN data traffic with deterministic payload bytes: for an event
with stream-local sequence `n`, payload byte `i` is `(n + i) mod 256`.

| Stream | Identifier identity | Form and payload | Steady schedule |
| --- | --- | --- | --- |
| Classic-A | Standard IDs `0x300` through `0x307`, rotated by `n mod 8` | Classic data, 8 bytes | Every 2 ms |
| Classic-B | Standard IDs `0x400` through `0x40F`, rotated by `n mod 16` | Classic data, 8 bytes | Every 2 ms |
| FD | Extended IDs `0x18FF5000` through `0x18FF5007`, rotated by `n mod 8` | FD data, BRS on, error-active; payload length rotates 8/16/32/64 bytes | Every 2 ms |

At a shared timestamp the canonical producer order is Classic-A, Classic-B,
then FD. The burst begins after steady state at virtual `600 s`: Classic-A is
then emitted every 200 microseconds, while Classic-B and FD are emitted every
400 microseconds, retaining the same shared-timestamp order and stream-local
rotations. This exact schedule declares the profile's identifier format,
numeric IDs, form, payload/DLC, and FD flags without claiming CAN wire
arbitration or bitrate timing.

## Trace experience target

At the profile's rate, a user should be able to:

- inspect raw frames in stable, ordered, cursor-paged trace views;
- see the current value of selected decoded signals update live;
- pan or zoom a selected signal chart without losing narrow extrema; and
- see an unambiguous capture-health state, including known loss/gaps.

The UI is a projection consumer. It may batch delivery (initial design target:
20–60 visual updates/s), coalesce a latest-value table, and downsample chart
data for the current viewport. It must not silently discard, reorder, or
become the canonical source of raw capture evidence. T4 will choose and test a
chart-decimation algorithm; retaining extrema per visible time bucket is an
initial hypothesis, not yet a generic visualization contract.

## Acceptance checks for the next probe

1. A deterministic virtual generator produces exactly the declared count,
   channel assignment, payload sequence, flags, and canonical ordering without
   wall-clock waits.
2. Its observable count is exactly 1,000,000 successful `VirtualBusMonitor`
   observations, regardless of the number of logical receiver mailboxes.
3. The workload data is portable Rust-core input and does not require a desktop
   UI, filesystem recorder, physical adapter, or a CAN wire-timing model.

## Decision inputs for F3 and T4

This workload deliberately applies pressure but does **not** choose the
recorder contract. F3 must decide queue ownership/capacities, backpressure,
loss/gap and disk-error fact shapes, capture-health state, finalization,
timestamp/order guarantees, and the meaning of replay equality. T4 must decide
the requested-page/live-point bounds and the chart algorithm. T2 then tests
the chosen F3 contract against this workload.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| The profile has the declared Classic/FD event, byte, and identity shape. | Planned `representative_workload_contract::steady_state_has_exact_channel_counts_identity_and_payload_mix` counts 500/500/500 events per virtual second, ID rotations, forms, flags, and the four FD lengths. | A generator containing only short FD payloads, only 64-byte FD payloads, or a standard FD identifier fails the profile-shape assertion. | It represents any particular vehicle, ECU, or company network. |
| The burst has a stable one-million-observation total. | Planned `representative_workload_contract::full_profile_has_one_million_monitor_observations` counts only `VirtualBusMonitor` observations and asserts the 5,000/2,500/2,500 burst distribution. | Adding mailbox deliveries or transmit lifecycle facts to the count fails. | Physical-adapter timestamp fidelity, wire timing, and sustained host throughput. |
| Virtual execution is reproducible. | Planned `representative_workload_contract::repeat_runs_have_equal_ordered_monitor_observations` compares canonical order, virtual timestamps, flags, and payloads across equal runs. | A reordered channel/frame schedule fails equality. | Recorder, replay, disk behavior, native rendering, and OS scheduling. |

## Non-goals

- A production performance promise, benchmark threshold, storage-file size,
  durable recorder, replay format, queue/loss policy, or physical-adapter
  claim.
- CAN wire arbitration/load simulation, real-time guarantees, or bus bitrate
  utilization estimation.
- Changing the existing motor-v1 fixture into a throughput fixture.
- Making the desktop UI redraw once per received frame.

## Measurement proposal for T2/T4

This is a proposed measurement protocol, not implemented benchmarks or an
accepted release SLA. Separate deterministic workload correctness from
wall-clock throughput and native presentation measurements. Advancing ten
virtual minutes quickly does not prove ten minutes of real-time acquisition.

Measure three boundaries separately, then their combined pressure:

| Boundary | Measurements | Correctness guard |
| --- | --- | --- |
| Intake / recording | Facts and payload bytes/s, queue high-water marks, sink latency, file/chunk/index growth, CPU and resident memory, loss/refusal counts. | Exact accepted/persisted/reopened sequence under a clean fixture; declared refusals and injected failures stay explicit. UI closure or slowdown cannot silently discard capture evidence. |
| Query / projection | Time-range/page-query latency, bytes/points returned, decode cost and cache/memory bounds as history grows. | Raw references, narrow extrema and known gaps survive projection; a larger recording does not require loading it all. |
| Native UI | Host-receipt-to-view latency, click/selection/zoom latency, frame/render duration, long stalls, visible rows/points and resident memory with one and two views. | Latest-message coalescing and chart aggregation stay labeled; displayed omission is not recorder/source loss. Scope changes and pause-follow do not scramble selection. |

Use one fixed machine/configuration and optimized builds, record OS/runtime,
commit, workload, selected signals, pane count, viewport and disk details.
Warm up, repeat at least three times and retain raw measurement summaries;
report median and p95 (p99 where sample counts justify it), plus maxima/stalls.
Time host-receipt-to-view on a compatible monotonic clock; do not subtract
unmapped device timestamps from host/UI clocks. Record the achieved visual
refresh rate separately from input frame rate. An initial 30-Hz view and
p95 interaction response below 100 ms are candidate usability targets to
discuss after the first baseline, not current guarantees or hard CI gates.

Start with D3's one-million-observation shape and its burst. Later add a
long-duration history profile and a separately paced native soak. At a
hypothetical steady 1500 frames/s, two days contains 259,200,000 frames, before
other facts; this sizing example is not a support claim. The current 4096-fact
physical stream and in-memory virtual journal cannot demonstrate that scale.
Chunk/index redesign, retention/disk-full policy, resource limits and recovery
need their own acceptance plan. A quick large-history query probe cannot
substitute for real-time acquisition and long-duration leak/recovery evidence.

Keep the baseline as a regression aid: rerun the affected boundary after
changes to capture, storage, queries, decimation, renderer or subscriptions,
and the combined workload at feature/release milestones. Routine palette/text
changes use focused UI tests, not a two-day soak or full performance suite.
Investigate regressions above measured run-to-run noise before optimizing;
reduce the actual bottleneck and repeat correctness guards afterward. Do not
improve a chart score by hiding loss, dropping unreported samples or slowing
the producer without reporting the changed workload.

## Follow-on

This profile is D3's initial discovery result. The next decision is F3:
recording truth—lossless conditions, queue ownership/capacity, loss/gap and
disk-error facts, finalization, and recorder health. T2 then implements the
smallest recorder/replay probe against this profile; T4 uses the same profile
to assess desktop trace delivery and rendering.
