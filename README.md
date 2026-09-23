# Cansim

Cansim is a simulator-first CAN workbench for learning, testing, and eventually
engineering workflows. It makes virtual CAN/CAN FD networks observable and
repeatable first, then adds optional physical adapters and HIL—without making
hardware necessary for normal development.

## Quick start

Cansim currently includes a small, tested Rust CAN-domain library and a
runnable virtual motor tracer: immutable Classic/FD frames, an explicitly
clocked/scheduled virtual CAN session with typed transport facts, and a
synthetic motor ECU that uses both Classic CAN and CAN FD. There is no desktop
application, durable recording/replay, or hardware gateway yet.

1. Install Rustup; the pinned Rust toolchain is selected automatically from
   `rust-toolchain.toml`.
2. Run the first fully virtual tracer—no ESP32, network access, or wall-clock
   waiting is involved:

   ```text
   cargo run --quiet --locked -p cansim-cli -- demo motor-v1
   ```

   Add `--trace` to print all 11 raw observed frames and payload bytes. Add
   `--html target/cansim/motor-v1-demo.html` to generate a static visual report
   without choosing a desktop framework.
3. Run `cargo xtask check` to verify formatting, linting, deterministic tests,
   and local documentation links.
4. Read the [virtual motor tracer tutorial](docs/user-guide/virtual-motor-tracer.md)
   and the [user guide](docs/user-guide/README.md).
5. Keep experiments virtual by default. The ESP32 bench is isolated and
   opt-in; do not use Cansim on a vehicle or safety-relevant network.

## Learn more

- [Documentation map](docs/README.md)
- [Product vision and scope](docs/product/vision-and-scope.md)
- [Architecture overview](docs/architecture/overview.md)
- [First virtual tracer-bullet plan](docs/plans/motor-virtual-ecu-tracer-bullet.md)
- [ESP32 HIL bench](hil/README.md)
