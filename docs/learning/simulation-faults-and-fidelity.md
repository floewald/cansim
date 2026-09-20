# Simulation faults and fidelity

## The central distinction

A completed observation/event record is **immutable evidence**. Its embedded
CAN frame's identifier, form, DLC, and payload, together with the event's
timestamp metadata and provenance, do not change after the event has occurred.

The simulated world is mutable. A motor's position, an ECU's task state, a
controller's error state, and an active fault can change over virtual time and
produce new frames/events.

```text
send intent ──> optional fault rule ──> emitted frame or explicit outcome
                      │
                      ├── suppress it
                      ├── delay it
                      ├── derive a new, valid frame with changed application data
                      └── change ECU/controller/plant state
```

The original intent and any derived result stay separately recorded. This is
better than a mutable frame because tests can explain what was meant to happen,
what fault was active, and what actually happened.

## What “manipulating a frame” can realistically mean

| Scenario | Good virtual representation | Realism note |
| --- | --- | --- |
| A simulated ECU sends a wrong position value | Generate a new valid CAN frame with an invalid-for-the-fixture payload. | Realistic application/ECU fault: CAN can transport valid bytes that make no semantic sense to the receiver. |
| Status stops arriving | Stop the periodic status task or suppress its next scheduled emissions. | Realistic ECU/application availability fault. |
| Motor jams or sensor is stuck | Change plant/sensor state; later status frames reflect it. | Realistic plant/model fault. |
| Receiver ignores a command | Change that receiver's software state/rule. | Receiver-local fault, not a bus-wide frame loss. |
| A frame is delayed or suppressed | A named logical-transport rule changes scheduling or drops the pre-transmit intent. | Valuable abstraction, but must be labeled; it is not automatically a physical CAN failure. |
| A CAN bit/CRC/stuffing error occurs | Emit a typed controller/wire-fault result, not a corrupt data frame delivered to one ECU. | On real CAN the corrupted frame is normally detected, signalled as an error, and retried/discarded. |
| Node reaches bus-off | Change an endpoint's simulated controller state and its transmission behavior. | Useful logical scenario; real error-counter dynamics belong to a later fidelity level. |
| Recorder or serial data is lost | Emit recording/adapter gap evidence with source and count/time interval marked known, estimated, or unknown. | Observation fault, not proof that the bus lost a frame. |

## Fault layers

Every fault rule needs a target, layer, start time, reason, optional seed, and
recorded outcome. This prevents a useful test abstraction from being presented
as a physical fact.

| Layer | Examples | First suitable level |
| --- | --- | --- |
| Plant / model | Motor jam, slow motion, stuck end stop, frozen sensor. | Controlled virtual faults. |
| ECU / application | Periodic status task stops, valid frame has wrong logical value, command is ignored. | Controlled virtual faults. |
| Receiver-local | One simulated ECU receives late/ignores a command. | Controlled virtual faults; never label it as bus loss. |
| Logical transport | Drop, delay, or inject a valid unexpected frame. | Controlled virtual faults with explicit provenance. |
| CAN controller | Offline, error-active/passive, bus-off, recovery. | Virtual controlled faults; physical observation later. |
| Wire / electrical | CRC, bit/stuffing errors, ACK/retry, short circuit, dominant-stuck. | Hardware/controller-fidelity work; do not fake these as normal frames. |
| Observation / recorder | RX queue overflow, serial corruption, disk/UI pressure. | Separate adapter/recorder health events. |

## Fidelity ladder

1. **Nominal deterministic simulation** — the current motor scope. It proves
   application behavior, virtual timing, trace semantics, and deterministic
   rerun equivalence without claiming electrical CAN behavior.
2. **Controlled virtual faults** — the next valuable layer. Every fault is
   explicit, deterministic, versioned, and re-runnable.
3. **Bus-aware logical simulation** — future arbitration, queue, load, and
   approximate bitrate/frame-duration behavior. It must publish its assumptions
   and is justified only by a real latency/load requirement.
4. **Controller/wire fidelity and HIL** — actual controller state, ACK/retry,
   physical wiring/transceiver behavior, and adapter-provided timestamp
   quality. Hardware timestamps require an adapter that actually supports them;
   this cannot be proven by the current virtual model.

## What the current ESP32 bench can prove

The two ESP32 nodes are useful for Classic-CAN wiring, gateway framing,
disconnect/reconnect, capability rejection, node availability, and limited
controller recovery observations. They cannot safely or repeatably prove:

- CAN FD behavior;
- bit corruption, CRC/stuffing errors, or electrical shorts;
- exact bus timestamps or high-load lossless capture;
- reliable, controlled high-load or multi-node arbitration/load/timing
  behavior.

Safe later HIL scenarios include a controlled board reset/power-cycle,
motor-ECU firmware test mode that stops its periodic publisher, malformed
serial packets, USB reconnection, and gateway rejection of an FD request before
bus transmission. A bitrate-mismatch/recovery experiment is only appropriate
on this isolated owned bench with a written procedure, known reset/recovery
path, no other equipment attached, and manual supervision; it is not CI.
Never hot-manipulate CANH, CANL, ground, termination, or power wiring to create
a fault. Electrical fault injection is out of scope for this non-isolated
learning bench.

## Rules for Cansim

- The fault injector is virtual-only by default. It has no implicit access to a
  physical adapter.
- UI and recordings must visibly distinguish `virtual-injected`,
  `virtual-derived`, `adapter-reported`, and `Cansim-inferred` conditions.
- Same fixture version, commands, fault rules, and seed must produce the same
  virtual event sequence and deterministic rerun result. Trace-playback
  semantics remain a later F2/F3 decision.
- Passive trace/recording subscribers must not alter simulation behavior.
- Physical fault operations, if ever supported, require their own selected
  target, explicit arming, procedure, and audit trail.
