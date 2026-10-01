# ESP32 firmware

ESP32 firmware belongs here, isolated from desktop/simulator code.

Planned first components:

- `bringup-pingpong/`: pinned ESP-IDF C, disposable two-board Classic-CAN
  wiring tracer; it is bench-only and must not grow into the gateway. Its
  portable codec/state machine has host tests. Its default `safe` firmware
  profile remains electrically disabled; its physical profile also requires
  D4 board/pin verification in an ignored local configuration.
- `gateway/`: USB serial ↔ Classic CAN bridge with typed lifecycle/error events.
- `simulated-ecu/`: periodic heartbeat/status plus command/response behavior.

Implemented H1 foundation:

- `h1-portable-cores/`: separate host-tested C gateway-envelope/classification
  and `motor-target-v1` ECU cores. This is not an ESP-IDF project, cannot
  flash a board, and cannot send a physical CAN frame. It is the portable
  input to the later named gateway and motor-ECU firmware projects.

H0's ESP-IDF C choice is deliberately local to electrical bring-up. The
language/build choice for the real gateway and simulated ECU remains a later
H1 decision, governed by their protocol, safety, and timing contracts.
