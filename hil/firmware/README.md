# ESP32 firmware

Future ESP32 firmware belongs here, isolated from desktop/simulator code.

Planned first components:

- `gateway/`: USB serial ↔ Classic CAN bridge with typed lifecycle/error events.
- `simulated-ecu/`: periodic heartbeat/status plus command/response behavior.

The implementation language and build system are deliberately undecided. The
first choice must respect the HIL protocol contract, reproducibility, and the
Classic-CAN-only capability of the available hardware.
