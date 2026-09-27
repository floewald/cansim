# `motor-v1` fixture boundary

## Status

The fixture shape is approved. Its pure `MotorPlant`, local CAN codec, stateful
`MotorEcu`, and deterministic virtual-time scenario are implemented in the
separate `cansim-motor-v1` crate with fixed-step, malformed-input, byte-
contract, and virtual-bus tests. The `cansim-cli demo motor-v1` command runs a
one-second summary, optional raw trace, or a self-contained read-only HTML
workbench snapshot through the separate application report layer. Its controls
filter already-rendered virtual evidence only; they do not control simulation
or hardware. It is a synthetic learning/demo network and an integration-test
asset; it is not a Cansim core API, workplace message database, or generic
actuator framework. See the [virtual motor tutorial](../user-guide/virtual-motor-tracer.md).

## Ownership

```text
generic Cansim CAN/simulation core
      ↑
motor-v1 fixture
  ├── MotorPlant: pure deterministic position/end-stop behavior
  ├── MotorEcu: fixture-local command/status codec and periodic behavior
  └── MotorScenario: demo commands and expected results
```

The core owns frames, virtual CAN delivery, virtual time, scheduling, and trace
contracts. The fixture owns motor position, speed, end stops, synthetic IDs,
payload layouts, and expected traces. The core must never import the fixture.

The implemented plant accepts a typed fixture command and produces a typed
mechanical state for exactly one 10 ms tick. It deliberately has no CAN ID,
payload, virtual-clock, or scheduler dependency. The implemented `MotorEcu`
owns command decoding and status publication; the implemented scenario owns
delivery from the core's mailbox and use of the core's wake-up queue.

## Fixture CAN identity

The synthetic message identities include the CAN identifier format; the raw
number alone is not enough.

| Message | Full raw CAN identity |
| --- | --- |
| `MotorCommand` | **Standard** 11-bit `0x100`, Classic CAN data, DLC 3. |
| `MotorStatusFd` | **Standard** 11-bit `0x101`, CAN FD data, 16-byte payload, BRS off, error-active ESI. |

An extended frame whose numeric identifier is `0x100` or `0x101` is unrelated
to this fixture. Its raw observation remains visible in a trace as `Other`; it
is not a malformed motor message. Conversely, a standard frame using one of
these identifiers with a wrong form, length, value, or FD flags is addressed
fixture traffic that the strict codec rejects.

## Default fidelity: ideal position plant

The first profile is intentionally simple: constant commanded speed between
two end stops, no inertia/current/voltage/PID/thermal behavior, and a clear
periodic status. It is sufficient to prove Cansim's virtual transport, trace,
deterministic scheduling, test harness, and later panel boundary.

## Future fidelity profiles

A later actuator-plant profile may model effects such as brushed-DC commutation
and ripple **only if the target motor is brushed and a concrete control/learning
use case supplies parameters or reference data**. PWM, gearing, encoder
quantization, and control-loop sampling can also produce ripple.

This is a plant/model concern, not a CAN-core concern. It needs a separately
selected deterministic integration/sampling/filtering model and waveform tests.
At a slow CAN status period, ripple may be averaged out or aliased; it must not
be claimed as visible in CAN traffic unless the simulated sensor/ECU sampling
path explicitly produces it.

## Reuse paths

- Default virtual learning/demo network.
- Deterministic integration fixture for CAN core and trace tests.
- Future panel/automation acceptance scenario.
- Behavioral reference for HIL test vectors.

The built-in demo currently offers two fixed application-owned presets:
`forward` and `forward-stop-reverse`. They are deterministic input examples for
the trace UI and future panel boundary, not a general scenario-file format.

The physical ESP32 profile remains a separate Classic-CAN variant. It shares
motor meaning and golden vectors, but it does not carry the virtual fixture's
CAN-FD status frame.
