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

## Planned canonical commands

The scaffold will provide one command surface (likely `just`):

```text
just fmt       # format Rust and UI code
just lint      # static analysis and type checks
just test      # normal deterministic test suite
just test-core # domain and integration tests
just test-ui   # critical desktop flows
just coverage  # coverage report
just check     # full local quality gate
just hardware  # opt-in ESP32 bench validation
```

Local hooks and CI will invoke these same commands, never a parallel secret
workflow.

## Ready and done

A meaningful slice is ready when scope, acceptance criteria, verification
commands, risks, and non-goals are known. It is done when its criteria pass,
tests exist at the appropriate layer, architecture remains intact, and any
known trade-off is documented.
