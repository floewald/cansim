# Cansim

Cansim is a simulator-first, automation-friendly CAN workbench. It is intended
to make CAN traffic observable, reproducible, and testable—from a virtual
network, through an ESP32 learning bench, and eventually with professional CAN
interfaces.

## Status

The project is in foundation planning. There is deliberately no application
scaffold yet: scope, safety, architecture, and the development harness come
first.

The tool must not be used to transmit traffic on a vehicle or safety-relevant
network until the relevant safety controls, hardware support, and validation
are implemented and reviewed.

## Read first

- [Product vision and scope](docs/product/vision-and-scope.md)
- [Capability and decision map](docs/product/capability-and-decision-map.md)
- [Contract stack and tracer bullets](docs/plans/contract-stack-and-tracer-bullets.md)
- [Architecture](docs/architecture/overview.md)
- [Protocol-family boundary (ADR)](docs/adr/0003-protocol-family-boundary.md)
- [Engineering harness](docs/engineering/harness.md)
- [CAN fundamentals primer](docs/learning/can-fundamentals.md)
- [Simulation and HIL primer](docs/learning/simulation-and-hil.md)
- [Simulation faults and fidelity](docs/learning/simulation-faults-and-fidelity.md)
- [LIN fundamentals primer](docs/learning/lin-fundamentals.md)
- [Open fundamental decisions](docs/plans/open-fundamental-decisions.md)
- [Prioritized backlog](docs/backlog.md)
- [Decision walkthrough](docs/plans/decision-walkthrough.md)
- [Architecture decision exploration](docs/plans/architecture-decision-exploration.md)
- [Automation and AI exploration](docs/plans/automation-and-ai-exploration.md)
- [Discovery findings](docs/discovery/workflow-findings.md)
- [Vector interoperability](docs/compatibility/vector-interoperability.md)
- [HIL bench](hil/README.md)

## Planned local workflow

Once the Rust/Tauri scaffold exists, a single set of repo commands will be the
canonical local and CI interface: formatting, linting, core tests, UI tests,
coverage, and an explicitly opt-in hardware lane. The intended command surface
is documented in the [engineering harness](docs/engineering/harness.md).
