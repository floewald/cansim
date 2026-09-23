# Contract stack and tracer bullets

## Purpose

A contract is a small, testable agreement between two parts of the system. It
states what one part may send, what the other may return, what failures mean,
and what it deliberately does **not** promise. It is not necessarily a large
file format or a permanent API.

For Cansim, separating contracts keeps a motor demo, a virtual rest-bus
simulation, and an ESP32 bench from becoming one tightly coupled program.

## The four contract layers

```text
UI / CLI / automation client
            ↓
application: session, selection, arming, audit
            ↓
CAN core: frames, events, capabilities, clock/scheduling ports
            ↑                         ↑
motor-v1 virtual fixture         ESP32 serial adapter
            ↑                         ↑
     motor behavior          physical Classic-CAN bus
                                      ↓
                               HIL acceptance vectors
```

| Layer | Owns | Must not own |
| --- | --- | --- |
| **1. Generic CAN core** | CAN frame validation, endpoint capabilities, observations, transmit lifecycle, clocks/scheduling ports, trace/recording ports. | Motor messages, ESP serial packets, DBC policy, UI widgets, or wiring. |
| **2. `motor-v1` fixture** | Motor state, end stops, motor message codec, periodic behavior, controller demo, expected logical results. | Generic CAN rules, real hardware I/O, USB serial, or product-wide configuration. |
| **3. ESP32 gateway adapter** | Translation between the Cansim CAN contract and an adapter-private USB-serial protocol; Classic-CAN capabilities; local safety enforcement. | Motor behavior, CAN FD emulation, generic Cansim event meaning, or UI policy. |
| **4. HIL acceptance suite** | Bench topology, wiring/bitrate facts, test vectors, causal expectations, and physical timing tolerances. | A different CAN model or a hidden alternate motor implementation. |

The source dependency is always inward:

```text
motor-v1 fixture ──depends on──> generic Cansim CAN/simulation contracts
ESP32 adapter     ──depends on──> generic Cansim CAN adapter contracts
generic Cansim    ──does not depend on──> motor, ESP-IDF, serial, or UI code
```

## What each contract looks like

These are illustrative shapes, not a full adapter API. The virtual-only
F1b.2a/F2a/F2b.1 shapes are implemented by
[ADR 0007](../adr/0007-virtual-can-journal-and-logical-transport.md),
[ADR 0008](../adr/0008-initial-discrete-virtual-time.md), and
[ADR 0009](../adr/0009-session-owned-virtual-scheduler.md); physical adapter
facts and replay semantics remain later decisions.

### Generic CAN core

```text
CanFrameV1
  = ClassicData | ClassicRemote | FdData
  = typed identifier + form-specific legal DLC/payload + CAN-specific flags

CanTransmitRequest
  = selected CAN endpoint + frame + correlation

CanFrameObservation
  = frame + capture point + timestamp provenance + optional source/capture sequence

CanAdapterEvent
  = TX accepted/result | controller state | lifecycle | capture loss
```

The important distinction is that a requested send, a queued send, a confirmed
result, and an observed frame are different facts. F1a selected a tagged,
typed journal for those facts in
[ADR 0004](../adr/0004-tagged-can-session-journal.md). F1b.1 selected the
three closed frame forms in
[ADR 0005](../adr/0005-v1-can-frame-forms-and-extension-seam.md). ADR 0007
implements virtual intent/acceptance/observation/completion, ADR 0008
implements manual virtual time, and ADR 0009 implements wake-up scheduling;
F1b.2b/F2b.2 still decide physical adapter fields and replay semantics.

### `motor-v1` fixture

```text
MotorPlant
  command + elapsed virtual time → new position/end-stop state

MotorEcu
  decodes fixture-local MotorCommand
  schedules MotorPlant updates
  encodes fixture-local motor status

MotorScenario
  supplies demo commands and checks expected logical state/trace
```

The fixture attaches through normal virtual-CAN APIs. Its message IDs and byte
layouts are synthetic test data, not Cansim core types or workplace definitions.
See [the motor fixture boundary](../fixtures/motor-v1.md).

### ESP32 gateway adapter

```text
Cansim CAN adapter contract
          ↕
adapter-private USB serial framing
          ↕
ESP32 TWAI Classic-CAN controller
```

The production gateway reports its actual Classic-CAN capability, requires an
explicit TX arm lease, and turns serial/controller facts into typed adapter
events. Its serial protocol is not the canonical Cansim event model.

### HIL acceptance vectors

```text
start state + input command bytes + allowed time advance
    → expected logical motor state + expected fixture bytes + causal order
```

Virtual and physical implementations share these semantic vectors, not source
code, exact timestamps, or necessarily the same wire profile. In particular,
the virtual 16-byte CAN-FD motor status remains distinct from the ESP32's
Classic-CAN status projection.

## The same layers support different use cases

| Use case | Needed layers | What it proves |
| --- | --- | --- |
| Frame monitor / manual virtual send | CAN core + virtual endpoint. | Frame validation, trace presentation, deterministic behavior. |
| Fully virtual motor demo | CAN core + `motor-v1` fixture. | SIL: simulated ECU behavior, timing, panels/tests later. |
| Rest-bus simulation around a real ECU | CAN core + selected fixtures + physical adapter. | The real ECU sees simulated peers; Cansim behavior is validated against causal expectations. |
| ESP32 motor HIL | Gateway adapter + physical motor ECU + HIL vectors. | Classic-CAN wiring, adapter behavior, and motor message semantics within tolerances. |
| Future Python/DSL scenario | Same core + fixture/configuration boundary. | Authoring flexibility without giving scripts ownership of timing or physical safety. |

A USB-to-CAN ESP32 by itself is an adapter integration test. It becomes a
rest-bus/HIL setup when the other ESP32 (or another real ECU) is the device
under test and Cansim simulates the surrounding network.

## Tracer-bullet sequence

| Step | Small proof | Deliberately excluded |
| --- | --- | --- |
| **H0: two-ESP ping/pong** | GPIOs, transceivers, termination, bitrate, ACK, and two-way Classic CAN. | Cansim protocol, CAN FD, motor behavior, timestamps, or high-rate capture. |
| **T1.1: pure motor plant** | Deterministic position/end-stop math with no CAN dependency. | Bus, UI, ESP32, detailed motor physics. |
| **T1.2: virtual motor fixture** | **Implemented:** Classic command, CAN-FD status, scheduler, one trace observation, and expected state vectors. | Hardware, DBC, persistent recording, faults, panels. |
| **T1.3: bundled demo** | **Implemented:** a default virtual network, application report, and CLI for learning and future UI/automation tests. | Generic fixture/plugin framework. |
| **H1: real gateway contract** | Cansim ↔ gateway serial mapping, capability discovery, arm/result/loss behavior. | CAN FD on this hardware and a full CANcase replacement claim. |
| **H2: motor rest-bus/HIL** | Cansim simulated peers around the physical ESP32 motor ECU, compared with shared vectors. | Exact host time, electrical fault injection, or virtual FD on the ESP32 bus. |

H0 may be done early as a disposable bench check. It does not unblock or
replace F1/F2/F5, which are still required before Cansim-connected gateway/HIL
work.

## Decisions that remain open

| Topic | Choices worth discussing | Why it matters |
| --- | --- | --- |
| Physical adapter vocabulary (F1b.2b) | Capture/echo vocabulary; capability/result shape; timestamp/provenance fields. | Defines what a physical trace and adapter can report honestly. |
| Simulation/replay evolution (F2b.2) | Deterministic re-run versus analysis replay, seeds, richer causal microsteps, later real-time pacing. | Determines replay truth without changing the implemented scheduler order. |
| Motor fidelity | Ideal kinematic plant; optional detailed actuator profile; controller/MIL model. | Determines learning/control value versus parameters and numerical complexity. |
| Fixture authoring | Compiled fixture first; later declarative definitions; later Python/DSL. | Determines ease of use without premature scripting/plugin complexity. |
| ESP firmware stack | ESP-IDF C; Rust; Arduino/PlatformIO. | Determines bring-up risk, reproducibility, and later firmware testability. |
| HIL gateway protocol | Debug text protocol; versioned binary protocol; legacy serial-CAN format. | Determines robustness, testability, and tool interoperability. |

None of these is silently selected by the tracer sequence. Each becomes an ADR
or implementation contract only after a focused discussion.
