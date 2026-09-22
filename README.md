# Cansim

Cansim is a simulator-first CAN workbench for learning, testing, and eventually
engineering workflows. It makes virtual CAN/CAN FD networks observable and
repeatable first, then adds optional physical adapters and HIL—without making
hardware necessary for normal development.

## Quick start

Cansim has begun with a small, tested Rust CAN-domain library: immutable
Classic/FD frames plus an in-memory, explicitly clocked/scheduled virtual CAN
session with typed transport facts. There is no runnable desktop application,
motor simulation, durable recording/replay, or hardware gateway yet.

1. Install Rustup; the pinned Rust toolchain is selected automatically from
   `rust-toolchain.toml`.
2. Run `cargo xtask check` to verify formatting, linting, deterministic tests,
   and local documentation links.
3. To understand the intended first experience, read the pre-release
   [user guide](docs/user-guide/README.md).
4. Keep experiments virtual by default. The ESP32 bench is isolated and
   opt-in; do not use Cansim on a vehicle or safety-relevant network.

## Learn more

- [Documentation map](docs/README.md)
- [Product vision and scope](docs/product/vision-and-scope.md)
- [Architecture overview](docs/architecture/overview.md)
- [First virtual tracer-bullet plan](docs/plans/motor-virtual-ecu-tracer-bullet.md)
- [ESP32 HIL bench](hil/README.md)
