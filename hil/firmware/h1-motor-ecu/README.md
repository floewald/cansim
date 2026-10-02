# H1 ESP32 simulated motor-ECU firmware

This separate ESP-IDF project wraps only `h1_motor_ecu_core`. Its `safe` image
never starts TWAI. Its physical profile is fixed to 500 kbit/s Classic CAN and
accepts only the exact `motor-target-v1` command. It can publish only the
portable core's fixed `0x101` status and `0x102` heartbeat intents—there is no
serial protocol or arbitrary raw-frame sender.

The fixed status/heartbeat publisher is intentionally automatic only in the
explicit physical, isolated-bench profile. Reported position always describes
the simulated plant. An optional, default-disabled LEDC adapter can drive the
SM-S2309S servo after explicit local power/pinout/GPIO verification. It produces
no boot pulses, requires accepted neutral target 500 first, and initially
allows only targets 400–600. Actuator refusals/failures are logged locally;
they do not change the fixture CAN status into measured shaft position.

The plant follows an ESP monotonic 10-ms schedule. Controller RX/TX alerts may
wake the task but cannot advance the plant: short scheduler delays catch up at
most four ticks, and a larger delay is explicitly skipped rather than creating
an unbounded output burst. A bus-off latches fixed-output publication off until
reset; it does not claim automatic controller recovery.

Bus-off also latches optional servo output off with a best-effort idle-low stop.
PWM-driver failures latch it off until reset. Gateway Disarm does not reach
the ECU as a stop command and does not remove servo supply or PWM holding.
Use the [servo preflight](../../docs/servo-actuator-preflight.md) and
[implementation checklist](../../../docs/plans/h2b-servo-demo.md) for setup and
software-versus-hardware evidence.

Use `../tools/h1ctl` from the repository root for all supported commands.
