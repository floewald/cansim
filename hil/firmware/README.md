# ESP32 firmware

ESP32 firmware belongs here, isolated from desktop/simulator code.

The [C5 CAN FD reference](c5-fd-reference/README.md) separates a synthetic
gateway/ECU exchange on the Mac from ESP32-C5 image builds. Its board and
wire acceptance are pending.

The separate [Rust gateway experiment](rust-gateway/README.md) has standalone
Rust-on-ESP-IDF RX and explicit guarded-target profiles, not a replacement
default for the C gateway. Its build-only tooling never flashes or opens
serial; exact deployment and physical acceptance require their own procedure.

The three projects ship their baseline `sdkconfig.defaults` (ESP32 target,
FreeRTOS 1000 Hz). Generated `sdkconfig*`, build output and local observed
board/port files stay ignored; only the exact baseline filenames are exceptions.
The firmware static gate includes `tests/sdk-defaults-contract.sh` to catch
missing/untracked/ignored inputs and accidental physical baseline settings.
No SDK activation or connected hardware is required for that shipping check.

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

Implemented guarded H1.1d ESP-IDF wrappers:

- `h1-gateway/`: a separate, fixed 500-kbit/s Classic-CAN gateway image. Its
  safe profile does not start TWAI. Its physical profile starts application-TX
  disarmed and normal controller mode exists only to acknowledge observed motor
  traffic. A separate `h2-tx` profile exists for the one grant-gated fixed
  motor-target command; it is built/flashed through its own manifest workflow,
  not the receive-only physical profile, and has no HIL claim until tested.
- `h1-motor-ecu/`: a separate, fixed `motor-target-v1` simulated ECU image.
  Its safe profile does not start TWAI. Its physical profile can receive only
  the fixture command and can publish only fixed status/heartbeat frame intents.
- `tools/h1ctl`: guarded build/flash/monitor commands. Physical operations
  require an exact role, an exact supported USB-UART port, an ignored observed
  board configuration, and the literal `--isolated-bench` acknowledgement. A
  physical flash consumes—not builds—a matching physical-build manifest that
  binds the role, profile, source revision, ESP-IDF revision, local board
  configuration, flash arguments, and the hash of every image target that
  `flash_args` would write (including bootloader, partition table, and app).
  An optional ignored
  role-to-port binding adds a local tripwire; it is not a board-identity claim.

The implemented H1 gateway has a versioned USB packet stream; H2 adds scoped
grants and typed controller outcomes through the Cansim application session.
The isolated target/status/Disarm loop has
[HIL evidence](../fixtures/h2-guarded-target-2026-10-02.md). Native-window
operation, durable live recording, fault recovery, and optional servo output
remain separate verification steps.

An explicitly selected `fault-bench` profile now prepares one gateway serial
framing defect and a finite motor-ECU status pause. It has separate build/flash
commands and manifest identity, is off in normal images, and refuses H2
commands or servo output. Software tests do not prove the physical experiments.
The two selected experiments now have [HIL evidence](../fixtures/fault-bench-2026-10-09.md),
with both normal images restored; startup causes and broader recovery remain open.
Use the [fault-bench procedure](../docs/fault-bench-verification.md); restore
normal profiles afterwards.

The separate [v2 Source-fault diagnostic profile](../docs/session-v2-source-fault.md)
injects one software failure at gateway startup, before UART admission. It uses
the real guarded Failed-report path, forbids application enqueue and has distinct
`v2-source-fault-build`/`v2-source-fault-flash` commands/manifests. It is not the
legacy framing fault image or an electrical fault generator. Normal profiles
remain unchanged; physical execution/restoration require their own approval.

H0's ESP-IDF C choice is deliberately local to electrical bring-up. The
language/build choice for the real gateway and simulated ECU remains a later
H1 decision, governed by their protocol, safety, and timing contracts.
