# Main integration checkpoint — 2026-10-09

## Scope and authorization

The user requested merging the accumulated work on GitHub and then syncing local
`main`. [PR #1](https://github.com/floewald/cansim/pull/1) integrates
`codex/hil-fault-bench`. A merge commit preserves reviewed slice commits rather
than squashing or rebasing them. Branch cleanup is not included.

At preflight, source code tip was `3bad159`; GitHub `main` was `4b0be71`.
All local and tracked remote branch tips were ancestors of the integration
branch. Local `main` was 108 commits behind it and GitHub `main` 129 behind it;
there were no unique main-side commits and the worktree was clean.
This integration also includes this documentation-only handoff. Consult the PR
and Git for final merge/sync receipts, not these historical preflight counts.

## Final local verification

- `cargo xtask check`: passed, including 322 deterministic Rust tests,
  formatting, core lint and Markdown validation.
- `cargo test -p cansim-desktop --offline`: 24 passed.
- `cargo clippy -p cansim-desktop --all-targets --offline -- -D warnings`:
  passed. Desktop is deliberately outside the ordinary core gate.
- All eleven frontend test scripts passed: H1, H2, shell, settings, hardware,
  chart, viewport, gestures, physical chart, bridge and latest messages.
- `npm --prefix apps/cansim-desktop run build`: TypeScript/Vite build passed.
- Portable C cores: host CMake configure/build and all four CTest cases passed.
- The code checkpoint already has bounded slice reviews, including the final
  finite-workspace adversarial implementation review. No duplicate broad review
  or hardware acceptance run was inferred from integration approval.

The documentation-only handoff receives another Markdown/diff check; it does
not require repeating unchanged-code tests. Local detailed logs are temporary
`/tmp/cansim-main-integration-*.log` artifacts, not committed recordings.

## Non-claims and return point

No serial port was opened and no ESP was reset, flashed, armed or commanded.
Portable host tests do not establish physical firmware/CAN behavior; builds
and component tests do not establish native-window rendering. Historical HIL
evidence remains scoped to its run records. No hosted CI run was added.

After GitHub merge, fetch, check out local `main` and fast-forward it to
`origin/main`; refuse divergence rather than reset or rewrite history. Verify
that all existing branch tips are contained and the worktree is clean.

The next slice remains native recording worker/command ownership and fake-source
UI controls over the [finite workspace](finite-recording-workspace.md), followed
by separately authorized live ESP recording acceptance. Long-running capture,
physical freshness, generic TX and servo motion remain separate backlog work.
