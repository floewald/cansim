# Developer getting started

## Current state

This repository is documentation-first: no Rust/Tauri application scaffold,
test suite, package manifest, task runner, or GitHub Actions workflow exists
yet. Do not expect `cargo`, `pnpm`, or `just` project commands to work here
until the first implementation scaffold deliberately adds them.

The next implementation target is the approved virtual motor tracer bullet.
It is blocked by the focused CAN event-contract, virtual-time, and local
toolchain/quality-gate decisions described in the
[decision walkthrough](../plans/decision-walkthrough.md).

## Read in this order

1. [Product vision and scope](../product/vision-and-scope.md).
2. [Architecture overview](../architecture/overview.md) and
   [simulation contract](../architecture/simulation-contract.md).
3. [Engineering harness](../engineering/harness.md) and the
   [local quality gate](local-quality-gate.md).
4. The relevant ADR and implementation plan—for the first slice, the
   [contract stack](../plans/contract-stack-and-tracer-bullets.md) and
   [motor tracer plan](../plans/motor-virtual-ecu-tracer-bullet.md).

## How we make a change

1. State the narrow outcome, non-goals, risks, and observable acceptance
   checks.
2. Keep the dependency direction intact: UI and automation clients use
   application services; application uses domain contracts; adapters depend
   inward on those contracts.
3. For non-trivial behavior, write the lowest-layer failing test first. Virtual
   time and virtual CAN are the normal proof environment.
4. Implement one small vertical slice, then run the local gate appropriate to
   the repository stage.
5. Update the user guide if the user-visible behavior changed, and update an
   ADR or plan if the architectural decision changed.

Hardware remains a separately selected, explicitly armed HIL lane. It is not a
substitute for deterministic virtual tests and must never be required for the
normal local gate.

## Toolchain decision, later

Foundation decision F6 will pin the Rust toolchain, Node/package-manager
versions, lockfiles, and one portable command surface. `just` is a reasonable
candidate, but it is not installed or selected by this repository today. We
will not document fictional commands or rely on shell-only behavior that fails
on Windows.
