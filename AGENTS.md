# Agent Guide

## Read by task

Use `docs/README.md` as the task-to-document map, not a request to load every
linked document. For resumed work, inspect Git and `docs/plans/current-work.md`
before repeating a completed checkpoint. Read selected instructions/contracts
completely; expand the route when the change affects another boundary.

- Implementation or workflow changes: `docs/engineering/harness.md` and the
  selected slice plan. Product scope changes also require
  `docs/product/vision-and-scope.md`.
- Ownership, dependency, adapter or protocol architecture changes:
  `docs/architecture/overview.md` and the relevant accepted ADR/contract.
- Simulation, fixture or virtual timing changes:
  `docs/architecture/simulation-contract.md` and the affected fixture contract.
- Unexpected behavior: `docs/engineering/diagnostic-analysis.md`; diagnosis
  alone does not authorize a repair.
- Physical-bus, firmware, actuator or automation-authority work:
  `docs/safety/physical-bus-and-automation.md` and the selected bench/protocol
  procedure, even if the work starts with virtual tests.

Repository skills in `.agents/skills/` route recurring delivery, diagnosis and
HIL work to these sources. They supplement this guide; they do not replace it.

## Non-negotiables

- Preserve the dependency direction: UI -> application -> domain -> adapters.
- AI/API usability is a first-class delivery requirement, not a later MCP
  add-on. Apply the [automation impact check](docs/engineering/harness.md#aiapi-impact-check)
  to feature plans, tests and documentation; record explicit coverage gaps.
- The virtual network is the default test and demo environment; hardware tests
  are opt-in.
- Use TDD for non-trivial behavior, especially timing, recording, decoding,
  simulation, transport, and physical-bus work.
- Do not make hardware transmission easier than virtual transmission. Keep
  arming, target selection, and audit requirements explicit.
- Keep imported Vector artifacts separate from Cansim-owned configuration.
- Prefer small vertical slices and tracer bullets for unknown or
  performance-sensitive paths.
- Keep raw evidence, decoded signals, UI projections and audit facts distinct;
  state what a test or recording does not prove.
- Before physical mutation, confirm current role/port, isolated target,
  wiring/actuator state and ownership. Old run records are not fresh permission.
  Do not kill a serial owner, silently arm, bypass a fault latch, or retry
  control until a fault disappears. A lost link/Disarm is not actuator-stop proof.
- Preserve user changes. Commit only the verified slice; push/merge require
  their own authorization. Follow `docs/engineering/git-workflow.md`: one
  bounded outcome/branch/PR from synchronized `main`, integrate before unrelated
  work, then sync `main`. Do not silently stack branches or reuse approval from
  a previous merge; inspect ancestry and the current handoff first.
