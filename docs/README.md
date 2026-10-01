# Cansim documentation

## Status vocabulary

Cansim is in the foundation-and-first-core-implementation stage. A pinned Rust
workspace, portable local quality gate, immutable CAN frame domain, and a
deterministic in-memory virtual CAN session/journal/scheduler exist. The first
user-runnable virtual motor CLI demo and its bounded observation-query probe
also exist. An experimental Tauri/React desktop tracer renders fixed virtual
motor reports but has no hardware or general-workbench capability. The isolated
H0 ESP32 tracer now has safe/physical firmware, host-level contract tests, and
one documented isolated two-node Classic-CAN ping/pong proof. There is still no
production gateway or durable recording/replay.

To keep planning useful without presenting plans as software, documents use
these meanings:

- **Implemented** means behavior exists in the repository and has its stated
  verification.
- **Approved target** means we agreed on the direction, but implementation may
  still be blocked by prerequisite decisions.
- **Candidate / proposed** means it is an option or a detailed plan that has
  not become a final contract.

## Choose a route

| If you want to… | Start here |
| --- | --- |
| Understand what Cansim will do | [Product vision](product/vision-and-scope.md), then the [capability map](product/capability-and-decision-map.md). |
| Run or show the current demo | [Demo getting started](user-guide/demo-getting-started.md), then the [virtual motor tracer tutorial](user-guide/virtual-motor-tracer.md). |
| Contribute or review a change | [Developer getting started](development/getting-started.md), then the [local quality gate](development/local-quality-gate.md). |
| Choose the right engineering or HIL workflow | [Workflows and rules](engineering/workflows-and-rules.md), then the detailed [engineering harness](engineering/harness.md). |
| Understand an accepted architectural boundary | [Architecture overview](architecture/overview.md), [simulation contract](architecture/simulation-contract.md), and the [ADR index](adr/README.md). |
| Understand the first end-to-end slice | [Contract stack and tracer bullets](plans/contract-stack-and-tracer-bullets.md), then the [motor fixture](fixtures/motor-v1.md). |
| Learn the domain concepts | [CAN fundamentals](learning/can-fundamentals.md), [frames to signal analysis](learning/trace-and-signal-analysis.md), [simulation and HIL](learning/simulation-and-hil.md), and [LIN fundamentals](learning/lin-fundamentals.md). |
| Work with the isolated ESP32 bench | [HIL guide](../hil/README.md). Hardware is opt-in and not needed for normal development. |

## How the planning documents fit together

| Document | Role |
| --- | --- |
| [Capability and decision map](product/capability-and-decision-map.md) | Product-level value, current status, and major trade-offs. |
| [Backlog](backlog.md) | Ordered work queue and dependencies. |
| [Open fundamental decisions](plans/open-fundamental-decisions.md) | Gate dashboard: what must be decided before virtual core work or each later feature. |
| [Decision walkthrough](plans/decision-walkthrough.md) | Suggested order and questions for making those decisions. |
| [Architecture overview](architecture/overview.md) | Accepted current boundaries and dependency direction. |
| [Plans](plans/README.md) | Reviewable plans for a particular risky or non-trivial slice. |

## Documentation as a product artifact

Markdown in this repository is the source of truth. A behavior change must
update the relevant architecture, developer, and user-facing documentation in
the same slice. Generated PDFs may be created under `docs/generated/`; that
directory is intentionally ignored by Git so that source Markdown remains
reviewable.
