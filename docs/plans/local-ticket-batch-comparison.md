# LOCAL-001 bounded batch comparison

Base 3ca96ab (PR168); branch `codex/local-ticket-batch-comparison`.
Deep lane: one explicit comparison of the owned faulty/corrected profiles for
1–7 unique selected cases, preserving selection order. Each side runs once in
its own isolated virtual session. Validate all inputs before any execution.
No retry loops, active-workspace mutation, arbitrary scripts, HIL, Jira access,
historical-build comparison or durable report store.

Application owns comparison semantics: Pass→Fail is regression, Fail→Pass is
improvement, equal complete verdicts are unchanged pass/fail; either inconclusive
makes that row inconclusive. No aggregate green verdict hides unknown evidence.
Every row embeds both complete original bounded reports, with definition/source
identities, raw references and separate clocks scoped by row and baseline or
candidate. These are fixed behavior profiles within this build, not two builds.

Native and MCP use one shared JSON projection. MCP requires virtual control;
read-only/revoked access refuses. A request contains baseline, candidate and
cases, no file paths or prose evaluation. One synchronous bounded operation,
no queue or cancel API; caller disconnect does not undo an admitted finite run.
Maximum 14 tiny virtual runs; encoded MCP response must fit below 262144 bytes.
UI: select baseline/candidate and cases, explicit Compare, disable duplicate
submits and inputs while pending, clear stale results on edits, display each
side's verdict and comparison and expose original reports. Never execute on mount.

## Acceptance and evidence

| Claim / boundary | Focused evidence / near miss | Non-claim |
| --- | --- | --- |
| Ordered application batch | Real LOCAL-001 comparison tests: both directions, equal profiles, evidence gap, deterministic order; empty/duplicate/unknown/over-limit refused | General scenario compiler or real bug fix |
| Application → native/MCP | Actual bridge permission/parity, complete reports and bounded wrapper; native producer fixture | Real Jira or hardware |
| Native DTO → UI | Producer fixture, selection and stale/duplicate/error tests; native walkthrough of comparison | Arbitrary renderer or platform support |

AI/API impact: covered by `cansim_local_ticket_compare` through the same
application execution/projection as native. Independent from live workspace and
physical grants. Update guide, tool example and current-work together.
One bounded read-only adversarial review targets false regression/pass claims
and evidence identity. Final core gate, changed native tests/strict lint and
reference frontend build/aggregate; docs/diff check. No physical operations.

## Checkpoint evidence

Red-first application tests initially failed for the absent comparison API;
the UI test initially failed for the absent component. Focused real-session
application and real bridge tests now pass. Full reports fit the existing MCP
reply bound. The native producer matches the checked-in seven-case UI fixture.
The original single-run fixture was regenerated because factoring model/case
validation changed its explicitly source-based identity.

One named read-only adversarial review (`ticket_batch_review`) passed with no
P1/P2 findings, covering verdict semantics, row/side evidence scope, shared
projection and control/revocation boundary. The frontend aggregate caught its
nested component loader missing the new component; the harness now loads the
actual comparison component and the aggregate passes.

Native walkthrough passed after unlock: the default seven-case run showed five
improvements, one unchanged pass and one inconclusive. Reversed models showed
five regressions with the same unchanged/inconclusive cases. Changing baseline
cleared the preceding result. Native screenshot inspection confirmed readable
controls and all seven result rows. No hardware was accessed.

Software gate receipt: 140 native tests and strict all-target native lint pass.
Reference Node24.21.0 npm clean install, build and complete frontend aggregate
pass. Documentation check passes for 380 Markdown files. Full `cargo xtask check` passes (format, strict lint, workspace tests and docs).
Native visual acceptance passes on this Mac; no physical or Jira acceptance
claimed. Code checkpoint `c8167ef` was used for the walkthrough. This receipt
changes no executable code, so existing software gates remain applicable.

Checkpoint: software and native acceptance complete. Integrate PR169 and
synchronize main, then start the agreed fixture-backed Jira adapter. Local logs:
`target/cansim/ticket-batch-comparison/`.
