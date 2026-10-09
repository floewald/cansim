---
name: cansim-diagnose
description: Investigate unexpected Cansim behavior, misleading diagnostics, missing frames, capability failures, or recording/UI discrepancies. Use for diagnosis and incident analysis; a diagnosis-only request does not authorize code repairs, flashing, or physical transmission. Not for routine feature delivery.
---

# Diagnose a bounded Cansim incident

Read the root `AGENTS.md`, then the complete
[diagnostic workflow](../../../docs/engineering/diagnostic-analysis.md).
Use the [documentation routes](../../../docs/README.md) to select the affected
contract and original evidence; do not load every historical plan.

1. Inspect current revision/worktree and preserve the smallest original
   artifact. State observed versus expected behavior, source/role, clocks and
   missing context. Consult the [corpus policy](../../../docs/engineering/trace-corpus-policy.md)
   before retaining a fixture.
2. Follow the workflow's boundary and hypothesis checks. Prefer a discriminating
   read-only check or existing deterministic test. Keep synthetic input separate
   from historical observations; report unknown causes as unknown.
3. Respect the requested outcome. For **diagnose/explain**, return the cause or
   remaining hypotheses and next safe check without editing code or adding
   tests. For an authorized **fix/test addition**, use `cansim-deliver-slice`
   for the failing regression, near miss, repair and focused verification.
4. If a useful check would open/reset/reflash hardware or transmit, use
   `cansim-hil-verify` and its current authorization/preflight gates first.
   A past role assignment or successful run is not current permission.

Finish with concise evidence-backed findings, confidence/uncertainty,
reproducer or proposed regression, and the next discriminating action.
Do not claim that a successful mitigation proved a historical root cause.
