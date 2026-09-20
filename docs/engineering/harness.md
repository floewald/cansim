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

Before the application scaffold exists, the only genuine local checks are
documented in the [local quality gate](../development/local-quality-gate.md). No
Rust test suite, desktop test, `justfile`, hook, or GitHub Actions workflow
exists yet.

The first scaffold will provide one portable command surface. F6 selects its
implementation—`just` is a candidate, as is a Rust task runner—but it must not
use shell-specific recipes that exclude Windows. The logical command surface
will be:

```text
fmt       # format Rust and UI code
lint      # static analysis and type checks
test      # normal deterministic test suite
test-core # domain and integration tests
test-ui   # deterministic UI/component flows
coverage  # coverage report
docs      # Markdown formatting and internal-relative-link checks
check     # normal local quality gate; excludes coverage and hardware
hardware  # opt-in ESP32 bench validation
```

For example, F6 may expose these through `just fmt` and `just check`; no such
commands are currently runnable. The chosen implementation must also add a
local documentation check for formatting and internal relative links without
requiring network access. `check` runs formatting, linting, the normal
deterministic test suite, and documentation validation; `coverage` produces a
measurement from that suite when a slice or milestone calls for it. Hooks and
optional CI invoke the same commands, never a parallel secret workflow;
hardware is always explicit and opt-in. Native desktop-window smoke tests may
be a separate supported-platform milestone when they are too slow or
environment-sensitive for the deterministic gate.

## Ready and done

A meaningful slice is ready when scope, acceptance criteria, verification
commands, risks, and non-goals are known. It is done when its criteria pass,
tests exist at the appropriate layer, architecture remains intact, and any
known trade-off is documented.
