# `motor-v1` fixture boundary

## Status

Approved as the first **fixture shape**, not implemented source code. It is a
synthetic learning/demo network and an integration-test asset; it is not a
Cansim core API, workplace message database, or generic actuator framework.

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

The physical ESP32 profile remains a separate Classic-CAN variant. It shares
motor meaning and golden vectors, but it does not carry the virtual fixture's
CAN-FD status frame.
