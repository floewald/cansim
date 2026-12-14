# Cansim

Cansim is a simulator-first CAN workbench for learning, testing, and eventually
engineering workflows. It makes virtual CAN/CAN FD networks observable and
repeatable first, then adds optional physical adapters and HIL—without making
hardware necessary for normal development.

## Quick start

For Windows x64, see the [PowerShell setup and virtual smoke test](docs/development/getting-started.md#windows-x64-development-and-virtual-smoke-test).

Cansim includes a Tauri/React engineering workbench, deterministic virtual CAN
models, Python-generated panels, supported recording profiles, bounded ARXML/DBC
and ASC/BLF handling, local ticket regressions and an MCP automation companion.
The normal UI is **Bench → Tickets (optional) → Run**. See the
[current capability map](docs/product/capability-and-decision-map.md) for exact
profile limits: configured-node recording, complete shared AI coverage, live
Jira and general CANoe compatibility are not yet implemented.

1. Install Rustup; the pinned Rust toolchain is selected automatically from
   `rust-toolchain.toml`.
2. Run the first fully virtual tracer—no ESP32, network access, or wall-clock
   waiting is involved:

   ```text
   cargo run --quiet --locked -p cansim-cli -- demo motor-v1
   ```

   Add `--trace` to print all 11 raw observed frames and payload bytes. Add
   `--html target/cansim/motor-v1-demo.html` to generate a self-contained,
   read-only workbench snapshot with timeline and frame-form filters. Add
   `--preset forward-stop-reverse` to run the built-in three-command sequence.
3. Run `cargo xtask check` to verify formatting, linting, deterministic tests,
   and local documentation links.
4. Open the native workbench (starts in Bench, with virtual mode selected):

   ```text
   cd apps/cansim-desktop
   npm ci
   npm run tauri -- dev
   ```

   Use the verified Node/npm versions from the
   [developer guide](docs/development/getting-started.md#frontend-runtime-and-validation).
   For recording and separately guarded ESP steps, see the
   [engineering workbench guide](docs/user-guide/workbench-reset.md). Hardware never connects automatically.
5. Read the [virtual motor tracer tutorial](docs/user-guide/virtual-motor-tracer.md)
   and the [user guide](docs/user-guide/README.md).
6. Keep experiments virtual by default. The ESP32 bench is isolated and
   opt-in; do not use Cansim on a vehicle or safety-relevant network.

## Learn more

- [Documentation map](docs/README.md)
- [Product vision and scope](docs/product/vision-and-scope.md)
- [Architecture overview](docs/architecture/overview.md)
- [First virtual tracer-bullet plan](docs/plans/motor-virtual-ecu-tracer-bullet.md)
- [ESP32 HIL bench](hil/README.md)
