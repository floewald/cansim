# Engineering harness

## Principles

- Acceptance criteria before a meaningful behavioral, architectural, or risky
  slice.
- TDD by default for non-trivial domain behavior and all bug fixes.
- Tracer bullets before committing to an uncertain transport, timing, file
  format, throughput, or UI-rendering design.
- Small vertical slices; no speculative plugin or protocol architecture.
- Visible module boundaries, comments explaining *why*, and measurements before
  optimization.

## Delivery lanes

Use a fast lane for a narrow, low-risk UI or documentation slice: write 3–5
observable acceptance checks, run targeted validation, then one final relevant
gate. Use a deep lane for transports, concurrency/timing, recordings, decoding,
simulation, diagnostics, performance-sensitive paths, or physical transmission:
write a fuller plan, define non-goals and performance expectations, and review
the plan before implementation.

## Test pyramid

1. Many deterministic domain tests for frame semantics, filters, DBC decoding,
   scheduler behavior, recording, replay, and virtual ECUs.
2. Integration and contract tests across virtual transport, serial framing, and
   interchange fixtures.
3. Thin desktop end-to-end tests for essential workflows.
4. Explicitly opt-in ESP32 hardware-in-the-loop tests.

Coverage is a blind-spot detector, not a percentage game. Risky features and
bug fixes must add tests at the lowest layer that proves the behavior.

## Local-first quality gate

F6a has selected a portable Rust-core command surface in
[ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md). It uses
a standard-library-only `xtask` binary invoked through Cargo, with no
shell-specific recipes:

```text
cargo xtask fmt
cargo xtask lint
cargo xtask test
cargo xtask test-core
cargo xtask docs
cargo xtask check
```

`check` runs formatting, linting, the normal deterministic test suite, and
offline documentation validation. A coverage tool, UI command surface,
hardware command, hook, and optional CI mirror are deliberately deferred; they
must not be faked as passing commands. F6b/T4 will select UI tooling only when
the desktop tracer gives evidence for that choice. Hardware remains explicit
and opt-in. Native desktop-window smoke tests will be a separate
supported-platform milestone when they are too slow or environment-sensitive
for the deterministic gate.

## Ready and done

A meaningful slice is ready when scope, acceptance criteria, verification
commands, risks, and non-goals are known. It is done when its criteria pass,
tests exist at the appropriate layer, architecture remains intact, and any
known trade-off is documented.
