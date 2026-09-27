# Virtual motor ECU tracer bullet

## Status

Approved as the first implementation target. Its Rust-core toolchain/quality
gate is implemented by [ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md),
and its virtual transport/clock/scheduler foundation is implemented by
[ADR 0007](../adr/0007-virtual-can-journal-and-logical-transport.md) and
[ADR 0008](../adr/0008-initial-discrete-virtual-time.md), plus
[ADR 0009](../adr/0009-session-owned-virtual-scheduler.md). The pure motor
plant, local CAN codec, stateful motor ECU, and deterministic virtual-time
scenario are now implemented in the separate fixture crate. A thin application
report and `cansim-cli demo motor-v1 [--trace] [--html PATH]` runnable demo are
also implemented. The optional HTML output is a read-only visual checkpoint:
its small embedded interaction filters pre-rendered virtual rows and samples,
not a desktop-shell decision or control panel. This plan is deliberately
narrow: it proves the simulator core before a desktop UI, hardware adapter,
DBC parser, CAPL replacement, Python, LIN, or production recording format
exists.

## Goal

Model a motor moving between two mechanical endpoints on deterministic virtual
time. A virtual controller sends commands; a virtual motor ECU publishes status.
The fixture supplies a realistic, understandable first system for future trace,
recording, replay, panels, and automation work.

```text
Virtual controller ── MotorCommand ──> virtual motor ECU
                         <── MotorStatusFd ──
                                      ↓
                         deterministic virtual clock
```

## Scope

### Included

- A single virtual CAN session and a motor/controller fixture.
- A Classic-CAN command and a CAN-FD status frame, so the fixture genuinely
  exercises both formats.
- Virtual time, periodic publishing, command handling, endpoint behavior,
  an in-memory event transcript, and deterministic rerun tests. Final
  recording/trace-playback semantics remain later F2/F3 work.
- A small logical message definition owned by the fixture; no DBC parser yet.

### Explicitly excluded

- Physical ESP32 traffic, LIN, diagnostics, ARXML/DBC/LDF parsing, BLF/MF4,
  persistent file recording, Python, a Cansim DSL, AI, and a desktop panel.
- Real motor physics: voltage, current, inertia, PID, thermal behavior, and
  mechanical load are deliberately out of scope.
- Fault injection is deliberately staged after this nominal tracer. The later
  fault layer must create/suppress/derive new events with provenance rather
  than mutate an already observed frame.
- A generic multi-protocol frame abstraction. This fixture uses the CAN module
  under the separate protocol-family boundary in
  [ADR 0003](../adr/0003-protocol-family-boundary.md).

## Logical motor contract

This is a synthetic learning network, not a workplace message definition.

| Message | Direction | Logical fields |
| --- | --- | --- |
| `MotorCommand` | controller → motor | Classic CAN: `enabled`, `direction` (`reverse`, `stop`, `forward`), `speed_percent` (0–100) |
| `MotorStatusFd` | motor → controller | 16-byte CAN FD: `position_ticks` (0–1000), `moving`, `direction`, `speed_percent`, `at_min_end_stop`, `at_max_end_stop`, rolling counter, reserved bytes |

Implemented fixture encoding, owned by this synthetic fixture:

| Frame | Proposed ID / form | Layout |
| --- | --- | --- |
| `MotorCommand` | Standard ID `0x100`, Classic CAN, DLC 3 | byte 0: enabled (`0`/`1`); byte 1: direction (`0` stop, `1` forward, `2` reverse); byte 2: speed percent. |
| `MotorStatusFd` | Standard ID `0x101`, CAN FD, 16-byte payload, no BRS in this first fixture | bytes 0–1: little-endian position; byte 2: status bits; byte 3: speed percent; byte 4: rolling counter; bytes 5–15: zero/reserved. |

`MotorStatusFd` byte 2 is exact: bit 0 is `moving`; bits 1–2 encode direction
(`0` stop, `1` forward, `2` reverse); bit 3 is the minimum end stop; bit 4 is
the maximum end stop; bits 5–7 are zero/reserved. The status direction and
speed are **effective physical motion**, not merely the last command: at an
end stop, the status reports `stop` and zero even if the stored command still
requests motion outward. Byte 4 is an unsigned eight-bit rolling counter that
starts at zero and increments after each status publication. The initial FD
flags are BRS off and error-state indicator `ErrorActive`.

The fixture codec is intentionally local test data, not a replacement for a
DBC/ARXML parser. The exact validation of IDs, DLC/payload length, FD flags,
and transmit/observation semantics belongs in the canonical event contract.
Its core/fixture boundary and future motor-fidelity profiles are documented in
[`motor-v1`](../fixtures/motor-v1.md).

## Deterministic behavior

- Initial position is `0` ticks, at the minimum endpoint.
- At 100% commanded speed, the motor moves `100` ticks per virtual second.
- Internally, position uses integer centi-ticks (`0…100000`), so a 1% command
  advances exactly one centi-tick per 10 ms scheduler tick. Published
  `position_ticks` is the floored integer-tick value; no floating-point math is
  used.
- The motor updates on fixed 10 ms virtual scheduler ticks; `MotorStatusFd`
  publishes every 100 ms.
- A controller frame is journaled and logically delivered at its transmit
  instant, then the motor consumes its mailbox in the `Input` phase of the
  next strictly future 10 ms tick. Therefore a command at time zero affects
  the 10 ms plant update; `Input → Plant → Publish` is the canonical order at
  a shared instant.
- An enabled non-zero direction moves position by `direction × speed_percent`
  centi-ticks per scheduler tick.
- Position is clamped to `[0, 100000]` centi-ticks. Reaching an endpoint sets
  the matching end-stop flag and stops motion; reversing releases that endpoint
  on the next update.
- Disabling or sending `stop` stops motion without changing position.
- Equal-time events use the implemented canonical scheduler order from
  [ADR 0009](../adr/0009-session-owned-virtual-scheduler.md). No test relies
  on wall-clock sleeps.

## Acceptance criteria

1. From position `0`, an enabled forward 100% command followed by one virtual
   second yields position `100` and periodic CAN-FD status events.
2. Advancing beyond the maximum clamps exactly at `1000`, marks the maximum
   endpoint, and emits no further position increase until reversed.
3. Reversing from the maximum reaches exactly `0` and marks the minimum
   endpoint.
4. Repeating the same virtual command/time sequence yields identical ordered
   event content and timestamps.
5. The 16-byte CAN-FD status is represented and retained in the in-memory event
   transcript without changing Classic-CAN command behavior.
6. The fixture and all tests run with no desktop UI, network access, wall-clock
   delay, ESP32, or CAN hardware.
7. Advancing directly to one virtual second produces the same motor state and
   ordered events as equivalent incremental advances.
8. Invalid addressed command payloads are rejected without mutating motor
   state. Physical FD-adapter capability rejection remains later F1b.2b work.

## Implementation sequence

1. `MotorPlant` is implemented with pure position/end-stop test coverage.
2. The fixture-local command/status codec and `MotorEcu` are implemented and
   tested without transport or wall-clock dependencies.
3. The virtual-session scenario implements mailbox delivery, 10 ms plant
   wake-ups, and 100 ms status publication using `VirtualCanSession` transport
   and the in-memory journal.
4. The application report and small command-line demonstration provide a
   user-facing trace summary, optional raw rows, and an optional static visual
   report without choosing a desktop shell.
5. Review actual boundaries and measurements before choosing a desktop UI or extending
   automation.

## Revisit triggers

- A real artifact reveals a required CAN/CAN-FD semantic absent from the model.
- The first trace-rendering probe reveals missing event/query metadata.
- A future motor model needs physical behavior beyond the deliberately simple
  position/speed/end-stop model.
