# Agent Guide

## Read first

Before changing behavior or architecture, read:

- `docs/product/vision-and-scope.md`
- `docs/architecture/overview.md`
- `docs/architecture/simulation-contract.md`
- `docs/engineering/harness.md`
- `docs/safety/physical-bus-and-automation.md`

## Non-negotiables

- Preserve the dependency direction: UI -> application -> domain -> adapters.
- The virtual network is the default test and demo environment; hardware tests
  are opt-in.
- Use TDD for non-trivial behavior, especially timing, recording, decoding,
  simulation, transport, and physical-bus work.
- Do not make hardware transmission easier than virtual transmission. Keep
  arming, target selection, and audit requirements explicit.
- Keep imported Vector artifacts separate from Cansim-owned configuration.
- Prefer small vertical slices and tracer bullets for unknown or
  performance-sensitive paths.
