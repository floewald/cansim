---
name: cansim-deliver-slice
description: Implement or prepare one authorized Cansim feature, regression repair, UI/docs change, or engineering-workflow update using the existing harness and a resumable checkpoint. Use for delivery, not diagnosis-only or broad research. Hardware actions additionally require the HIL workflow; selecting this skill does not authorize push or merge.
---

# Deliver one resumable slice

Read root `AGENTS.md` and the complete
[harness](../../../docs/engineering/harness.md). For resumed work, inspect Git
and the [current-work pointer](../../../docs/plans/current-work.md), then its
selected plan. Use the [documentation routes](../../../docs/README.md) for
affected contracts only; expand when ownership, semantics or authority changes.

1. Establish the current checkpoint and preserve unrelated user edits. Inspect
   ancestry/base before branching; do not regenerate completed work or pile up
   feature branches while integration approval is pending.
2. State one outcome, non-goals and observable checks. Choose the harness's
   fast/deep lane by risk, not diff size. Non-trivial behavior and bug fixes use
   a lowest-layer failing test plus a meaningful near miss before repair.
3. Implement only that slice. Keep raw evidence and inward ownership intact;
   add explanatory comments for non-obvious reasons rather than every line.
   Use `cansim-diagnose` for newly discovered unexplained behavior, and
   `cansim-hil-verify` before physical work. Unexpected faults do not authorize
   retries, latch bypasses or speculative repairs outside scope.
4. Run focused evidence first, then one relevant final gate from the harness.
   Do not run the whole suite for every checkpoint. Apply its risk-based review
   once with a named risk and stop condition; do not add parallel reviews merely
   for another opinion. Documentation changes need link/whitespace validation;
   skill routing/authorization changes additionally need the
   [scenario checks](../../../docs/engineering/skill-routing-checks.md).
5. Update relevant docs/plan and the short current-work pointer if the track
   changed. Inspect/stage only the verified slice and commit under the agreed
   workflow. Push only with user authorization; do not infer merge approval.

Hand off changed artifacts, actual test/review results, intentional non-claims,
remaining items and the next smallest step. Report blocked checks accurately;
a compiled UI is not native-rendering proof, and fake/virtual tests are not HIL.
For an authorized multi-slice batch, record this as a progress checkpoint and
continue through [continue-delivery](../cansim-continue-delivery/SKILL.md);
finishing one PR does not itself end that batch.
