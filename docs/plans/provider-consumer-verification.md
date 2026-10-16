# General provider–consumer verification

Base: synchronized main `fb0bda0`; branch
`codex/provider-consumer-verification`. Documentation-only fast lane.

## Outcome and acceptance

- [x] Generalize the existing harness boundary row beyond transport lifecycle:
  storage, decoding, application DTOs, project/runtime and future panels.
- [x] Check shared shape/version, identity, units/time, bounds, failure and
  success semantics only where the slice changes them.
- [x] Compose real collaborators at the selected upper boundary; substitute
  external I/O/time, not both sides of the contract under test. Include a
  positive case, meaningful near miss and the observable consumer result.
- [x] Keep existing unit/component evidence and one relevant final gate;
  no universal suite, mandatory framework or extra review tier.
- [x] Markdown/link gate (191 files) and whitespace inspection pass.

This generalizes the [existing lifecycle lesson](../engineering/harness-lessons-learned.md#2026-10-producer-and-consumer-lifecycle-tests-can-disagree-in-combination),
not a claim that earlier tests or all interfaces have been retrospectively
audited. No runtime, hardware, skill-routing or authority change.

## Batch continuation

After integration, implement bounded offline RX-v2 record pages through the
existing real writer → reader boundary. Keep the finite format/caps and
recovery semantics; do not label sequential scanning a long-running disk index.
Then document the long-storage and guarded/native demo decision gates and
effort ranges. UI, panel authoring and rest-bus product choices remain open.

Verify this docs slice with `cargo xtask docs` and `git diff --check`, then
integrate and synchronize main before the code branch. No unchanged Rust suite
or hardware attempt is needed for the workflow clarification.
