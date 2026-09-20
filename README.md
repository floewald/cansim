# Cansim

Cansim is a simulator-first CAN workbench for learning, testing, and eventually
engineering workflows. It makes virtual CAN/CAN FD networks observable and
repeatable first, then adds optional physical adapters and HIL—without making
hardware necessary for normal development.

## Quick start

Cansim is currently in foundation planning; there is no runnable application
yet.

1. To understand the intended first experience, read the pre-release
   [user guide](docs/user-guide/README.md).
2. To contribute, begin with [developer getting started](docs/development/getting-started.md)
   and run the real, current [local quality gate](docs/development/local-quality-gate.md).
3. Keep experiments virtual by default. The ESP32 bench is isolated and
   opt-in; do not use Cansim on a vehicle or safety-relevant network.

## Learn more

- [Documentation map](docs/README.md)
- [Product vision and scope](docs/product/vision-and-scope.md)
- [Architecture overview](docs/architecture/overview.md)
- [First virtual tracer-bullet plan](docs/plans/motor-virtual-ecu-tracer-bullet.md)
- [ESP32 HIL bench](hil/README.md)
