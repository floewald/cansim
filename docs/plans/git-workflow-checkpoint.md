# Git workflow checkpoint

## Scope

Base: synchronized `main` at `bbc80c5`; branch:
`codex/git-integration-workflow`. The user requested a clear branch/integration
procedure after the accumulated history was merged in PR #1. Documentation
fast lane only: no runtime changes, branch deletion, history rewrite, release
tags or version changes. Merge permission for PR #1 is not ongoing permission.

## Acceptance checks

1. One authoritative procedure defines branch creation, scope changes, commits,
   merge readiness, approval, GitHub merge and local synchronization.
2. Pending approval or a dirty/diverged checkout cannot silently create stacked
   work, discard changes, push direct to main or bypass a failing check.
3. Test evidence stays tied to a commit; changed code/base invalidates affected
   evidence. A software checkpoint does not invent HIL acceptance.
4. Harness/agent guide/workflow map route consistently to that procedure;
   current work names the integration result and the next bounded action.
5. Version/release implementation stays deferred; Markdown/diff checks and a
   bounded read-only scenario evaluation support this procedural checkpoint.

## Handoff

The procedure is linked from the harness, agent guide, workflow map and docs
index. A short GitHub PR template makes scope/evidence/limitations visible;
the current-work pointer is condensed to integration state and the return point.
F6c records the deferred draft-version decision; no version fields changed.

One fresh-context evaluator read the owning instructions and assessed seven
hypothetical scenarios without the expected-answer table: pending integration,
dirty/diverged main, reused merge approval, software-only/HIL-pending scope,
changed head/base, no-push link repair and deferred versioning. PASS: no
actionable P1/P2 ambiguity; no edits, builds, network or Git/hardware mutations
were performed by that evaluation. This proves bounded procedural interpretation,
not an automated Git guard or universal agent compliance.

`cargo xtask docs` and the final staged diff/whitespace check passed. No runtime
code changed, so no Rust/frontend suite was repeated. Push follows standing user
authorization; merge needs approval for this PR. The next product slice remains
native recording ownership/controls; do not start it on this workflow branch.
