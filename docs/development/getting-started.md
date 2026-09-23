# Developer getting started

## Current state

This repository has a small Rust-only implementation: a pinned Cargo workspace,
the transport-independent `cansim-core` domain crate, a separate `motor-v1`
fixture, a thin application report/CLI layer, and a portable `cargo xtask`
quality gate. There is no Tauri/React application, Node package manifest,
physical adapter, hardware command, or GitHub Actions workflow.

Install Rustup if needed. Cargo reads `rust-toolchain.toml` and will select (or
on a fresh machine, download) Rust `1.96.1` with `rustfmt` and `clippy`.

Run the complete current local gate from the workspace root:

```text
cargo xtask check
```

Run the user-facing virtual tracer independently of the development gate:

```text
cargo run --quiet --locked -p cansim-cli -- demo motor-v1 --trace
```

It proves no physical hardware behavior. F6a's Rust-core harness is settled by
[ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md).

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

## Current command surface

| Command | What it checks |
| --- | --- |
| `cargo xtask fmt` | Rust formatting without rewriting files. |
| `cargo xtask lint` | Clippy with warnings denied. |
| `cargo xtask test` | All deterministic Rust and Rustdoc tests. |
| `cargo xtask test-core` | The Cansim domain crate's tests. |
| `cargo xtask docs` | Markdown final-newline/trailing-whitespace and simple local-relative-link checks. |
| `cargo xtask check` | Format, lint, test, and docs in that order. |
| `cargo run --quiet --locked -p cansim-cli -- demo motor-v1` | One-second all-virtual motor tracer summary. Add `--trace` for raw frame rows. |

Coverage tooling, UI tests, Node/pnpm, desktop tooling, hardware commands, and
CI are intentionally deferred. See
[ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md) for the
reason and revisit points.
