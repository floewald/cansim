# ADR 0006: Rust core bootstrap and local quality gate

## Context

Cansim needs real, testable implementation progress without prematurely
choosing a desktop shell, Node toolchain, physical adapter stack, or hosted CI.
The first implemented slice is a pure CAN-domain value model, so its tooling
must work locally and portably on macOS, Windows, and Linux without relying on
Bash-only recipes.

The repository already has Rust/Cargo available, while `just`, a coverage
runner, desktop tooling, and a UI package manager are not selected. The project
also deliberately reserves hosted GitHub Actions minutes for a different site;
local validation must therefore be the source of truth.

## Decision

Use a deliberately narrow **F6a Rust-core bootstrap**:

- Pin Rust `1.96.1` in `rust-toolchain.toml`, with the `rustfmt` and `clippy`
  components and the minimal profile. Rustup may download that pinned toolchain
  on a new development machine.
- Use a Cargo workspace, resolver `3`, Rust edition `2024`, and a committed
  `Cargo.lock`.
- Start with `crates/cansim-core`: a dependency-free, transport-independent
  domain crate. It contains no UI, serial, networking, ESP32, or hardware
  dependency.
- Provide a standard-library-only `xtask` binary and Cargo alias. The supported
  local commands are:

  ```text
  cargo xtask fmt
  cargo xtask lint
  cargo xtask test
  cargo xtask test-core
  cargo xtask docs
  cargo xtask check
  ```

- `check` runs formatter verification, Clippy with warnings denied,
  deterministic Rust tests, then offline Markdown checks. The Markdown check
  covers final newlines, trailing whitespace, and simple inline local-relative
  link targets in the root README, `docs/`, and `hil/`. It refuses links that
  escape the workspace or use a local absolute path and ignores fenced/inline
  code examples. It deliberately does not claim to validate anchors, external
  URLs, reference-style links, or all Markdown semantics.
- The Cargo alias and dependency-sensitive test/lint tasks use `--locked` so a
  local quality run cannot silently rewrite the committed lockfile.
- TDD remains the default for domain and harness behavior. The first frame
  contract was introduced through failing tests before its implementation.

F6a does **not** select Tauri, React, Node/pnpm, a coverage-reporting tool,
desktop/UI tests, hardware commands, hooks, or hosted CI. Those are a later
F6b/T4 decision based on the desktop tracer bullet. A coverage measurement is
required when a slice or milestone asks for it, but no unsupported coverage
command is presented as if it works today.

## Consequences

- A contributor can run the same core checks through Cargo on all target
  development platforms, but native Windows/Linux execution still needs to be
  performed at milestones; a successful macOS run is not cross-platform proof.
- The initial test surface stays fast and virtual. No hardware is reachable
  through normal commands.
- `xtask` is source-controlled Rust rather than an unpinned shell-script
  convention. Its Markdown validator has its own tests and stays intentionally
  modest until a fuller documentation tool is justified.
- UI and coverage tooling remain visible deferred work instead of silently
  becoming accidental requirements for early domain contributors.

## Alternatives considered

| Alternative | Why not chosen now |
| --- | --- |
| Direct individual Cargo commands only | Works for a single developer, but does not provide one documented `check` gate or an offline documentation check. |
| `just` recipes | `just` is not installed and recipe shells can become platform-specific; no evidence yet justifies adding it. |
| Scaffold Tauri/Node with the core | Couples a pure domain tracer to an unvalidated desktop choice. |
| Hosted CI as the first gate | Conflicts with the local-first workflow and the project's limited hosted minutes. |

## Validation

- `cargo xtask check` passes from the workspace root.
- The frame-domain tests and the `xtask` Markdown-validator tests run without
  network, a desktop window, or hardware.
- The Cargo workspace contains no UI, adapter, serial, or hardware dependency.

## Revisit trigger

Revisit before a desktop/UI tracer, a coverage-required milestone, a supported
platform release, a hardware command, or a need for a more complete Markdown
parser. Each should add only the relevant toolchain and acceptance checks.
