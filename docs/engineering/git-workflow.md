# Git workflow

This is the authoritative branch/integration procedure. The
[harness](harness.md) owns test/review depth; the
[current-work handoff](../plans/current-work.md) owns the active checkpoint.
No release branches, new version numbers or mandatory hosted CI are introduced.

## Default: one outcome, one branch, one PR

```text
Synchronize main → branch → verified checkpoints → ready PR
→ merge approval → GitHub merge → synchronize main → next branch
```

An outcome is a useful feature or resolved fault, not an individual checkpoint
or necessarily an entire milestone. Keep internal implementation steps small;
they do not each require a branch, PR or merge.
Agree on acceptance checks and non-goals before starting. Use one active
delivery branch by default. Related checkpoint commits, regression repairs and
documentation stay on that branch; unrelated work does not. Subagents work
within its agreed scope rather than spawning a branch per task.

Lots of small commits are not inherently a problem. Long-lived integration
branches and unclear ancestry are. Do not rewrite already shared history just
to make a graph look tidy.

## 1. Start or resume

- Inspect the worktree, current branch, local/remote tips and existing PR state.
  Preserve user changes; no automatic stash, reset, forced checkout or deletion.
- For a new outcome, fetch `origin`, check out `main` and fast-forward to
  `origin/main`. Refuse unexpected local-only commits or divergence and explain
  them; do not push those commits merely to make the branches equal.
- Branch from that synchronized commit as `codex/<outcome>`, including for an
  independent docs/workflow change. Record the exact base, scope and acceptance
  checks in its plan. Never edit directly on `main` by default.
- For resumed work, inspect the actual checkpoint and run its next focused
  check; do not recreate the implementation. Only resume the recorded branch
  if its work is still open. A merged PR needs a new branch for new work.

If integration is awaiting approval, finish related repairs or discuss the next
slice, but do not append unrelated features or create a dependent branch.
Stop with a clear approval request. Independent parallel branches or a necessary
dependent stack are exceptions requiring an explicit base/dependency/integration
plan and user agreement; they are not the default agent workflow.

**Scope checkpoint:** before adding an item, ask whether it belongs to this
branch's acceptance outcome. If not, backlog it and integrate the current slice
first. If a slice becomes too broad, finish an independently useful subset and
update the plan/PR scope honestly. A milestone can need several small PRs.

## 2. Commit and verify efficiently

Commit coherent, verified checkpoints with outcome-oriented messages. A commit
can contain related code, tests and docs; do not commit every file or agent
activity separately. Shared checkpoint commits are not rebased, amended or
force-pushed as routine cleanup.

Use targeted checks during implementation. Run the final relevant gate once at
the merge boundary: normally `cargo xtask check` for code/architecture work,
plus affected desktop/firmware host checks; docs-only work uses the Markdown
and diff gate. Follow the harness's risk-based review rules rather than adding
duplicate reviewers or whole-suite runs for every checkpoint.

Tie evidence to the exact tested commit and command. New code, conflict
resolution, dependency or base changes require the affected checks again before
merge. Documentation-only receipts need Markdown/diff checks, not rerunning
unchanged code tests. Known failures must be fixed or explicitly scoped out
with user agreement and truthful acceptance claims; never label them passed.

## 3. When a PR is ready to merge

Merge after its bounded outcome is complete, not at a commit-count threshold,
usage-limit event or the end of an entire MVP milestone. Before requesting merge:

- Acceptance checks pass; tests/reviews required for this risk are closed.
- Relevant final evidence is current for the head and integration base.
- Architecture/docs/backlog and the resumption pointer match actual scope.
- The PR diff contains only intended work and no unreviewed conflict repairs.
- Limitations and pending hardware/platform/load evidence are visible.

Use the [PR template](../../.github/PULL_REQUEST_TEMPLATE.md) as a short receipt,
not a second plan. CLI-created PRs must include equivalent scope/evidence and
limitations even when their explicit body bypasses the template.

A software-only foundation may merge with HIL marked pending if its acceptance
scope is explicitly software-only. A PR promising verified physical behavior
is not complete until the agreed HIL proof exists. Integrating software grants
no permission to open, flash, arm or command hardware.

Push/PR creation is not merge approval. Ask for approval of the named PR/head
unless the user has explicitly granted an applicable standing merge policy.
Approval of one integration does not grant future automatic merges. Additional
material scope changes require renewed approval, not reuse of the old request.

**Current standing approval (2026-10-10):** the user permits GitHub merges of
verified, agreed-scope slices once the readiness checks above pass. Wait when
open product choices or discussions (for example UI direction) affect that
slice's scope, acceptance, dependencies or integration, or its scope has
materially changed. This removes the repeated merge question, not testing,
review, hardware preflight or explicit physical-action authorization. It does
not authorize branch deletion, history rewriting or bypassing protections.

**Refinement (2026-10-18):** for an active fault investigation, keep related
diagnostics, recordings metadata, regression tests, repair and verification on
one investigation branch/PR until the agreed fault-resolution outcome is
complete. Do not merge each diagnostic checkpoint under the earlier standing
approval. Use verified commits and a resumable handoff within the branch; keep
unrelated features out. An active investigation must remain unmerged until
the fault is fixed and the agreed verification is complete, or the user
explicitly changes that outcome. Already merged PRs are
not reverted or rewritten by this policy change. A software build or a budget
stop is not a reason to merge an unfinished investigation.

**Scoped outcome change (2026-10-19):** the user explicitly permits separating
verified, generally useful diagnostics and synthetic fault-handling coverage
from the unresolved native-handshake incident. That software-only outcome may
integrate once its normal gates pass, while [issue #86](https://github.com/floewald/cansim/issues/86)
retains the physical fault, hypotheses, evidence and HIL closure requirements.
No speculative fault repair was found to require a separate code branch. Merge
must not close the incident or imply root-cause, recovery or hardware acceptance.
This is a scoped change to that investigation's outcome, not permission to
merge unfinished repairs in general or perform another hardware experiment.

## 4. Merge on GitHub and synchronize locally

Default: a GitHub PR **merge commit**, preserving reviewed checkpoint identities.
Do not squash/rebase or directly push to `main` unless explicitly agreed for
that integration. Use `git log --first-parent --oneline main` for the compact
one-merge-per-slice overview; the full graph remains available for diagnosis.

Immediately before merge, verify PR base/head, mergeability, current relevant
checks and approval. Merge only the verified head (for example, GitHub CLI's
`--match-head-commit`). If the head/base changed, reassess affected evidence;
do not bypass protections, use an admin override or silently accept new work.

After GitHub confirms merged, fetch, check out `main` with a clean worktree and
fast-forward to `origin/main`. Verify matching tips, a clean tree and containment
of the merged branch. A clean fast-forward needs no repeated tests when its
resulting tree matches the verified tree. If other work joined `main`, reassess
the integration instead of claiming it was covered by the old result.

Hand off the PR/merge commit, checks, non-claims and next slice. This closes the
branch's delivery loop; the next behavior begins from synchronized `main`.

## Authorized multi-slice batches

When the user asks to continue across slices, complete the agreed ready work
without asking for another routine "go on" after each PR. The
[continuation skill](../../.agents/skills/cansim-continue-delivery/SKILL.md)
routes this loop; the rules above still apply separately to each slice.
Each PR must finish its verified integration and local `main` synchronization
before the next branch begins. Existing standing approval applies only within
its stated scope; a batch request does not create missing push/merge authority.

Keep the batch target, completed PRs, next action and decision gates in the
existing plan/handoff. Give progress updates at checkpoints; finish the turn
at the agreed outcome or a real stopping condition, not merely at a PR boundary.
Continue independent approved work around an open decision only when its
dependencies are satisfied. Do not broaden the batch to the whole backlog.

A skill cannot guarantee continuation across idle turns or session/resource
limits. An explicitly requested persistent Goal can carry the same outcome
across turns where supported; it does not change permissions. No recurring
automation or self-prompting workaround is needed. On interruption, preserve
the exact phase, head/base, checks and next action; reconcile them on resume
instead of repeating completed work. A budget stop is not outcome completion.

## 5. Cleanup and rollback

Merged branch names are pointers, not missing implementation. Offer cleanup
after synchronization; delete only explicitly approved exact local/remote
branches whose work is confirmed merged. Keep `main`, active worktrees and
unmerged work. No blanket pruning, forced deletion or historical rewriting.

For a regression on shared `main`, propose a focused fix branch or a GitHub
revert PR. Preserve the bad commit and its evidence; do not reset/force-push
shared `main`. Physical rollback still follows the separate HIL procedure.

## Versioning — deferred until the first shareable draft

Until a testable draft is ready, identify each test/build by its exact Git commit
and whether it had local modifications. Existing package/schema/protocol version
fields remain untouched; they are not a claim of a product release.

Before distributing that draft, decide the product version/pre-release naming,
release/tag process, changelog, platform artifacts and firmware/protocol/schema
compatibility reporting. Track this as a later backlog decision; do not add
SemVer automation, release branches, tags or package bumps now.
