# H1 ESP32 simulated motor-ECU firmware

This separate ESP-IDF project wraps only `h1_motor_ecu_core`. Its `safe` image
never starts TWAI. Its physical profile is fixed to 500 kbit/s Classic CAN and
accepts only the exact `motor-target-v1` command. It can publish only the
portable core's fixed `0x101` status and `0x102` heartbeat intents—there is no
serial protocol or arbitrary raw-frame sender.

The fixed status/heartbeat publisher is intentionally automatic only in the
explicit physical, isolated-bench profile. It is a simulated ECU, not a real
actuator and not a general CAN node. Controller alerts are logged locally; this
slice neither turns them into gateway events nor proves delivery, ACK, timing,
or HIL behaviour.

The plant follows an ESP monotonic 10-ms schedule. Controller RX/TX alerts may
wake the task but cannot advance the plant: short scheduler delays catch up at
most four ticks, and a larger delay is explicitly skipped rather than creating
an unbounded output burst. A bus-off latches fixed-output publication off until
reset; it does not claim automatic controller recovery.

Use `../tools/h1ctl` from the repository root for all supported commands.
