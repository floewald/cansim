# Local quality gate

## Principle

Every contributor must be able to validate a change locally before committing.
GitHub Actions are optional mirrors of the local gate, not a requirement
for everyday development and not a source of truth that consumes the project's
limited hosted minutes.

## Current Rust-core gate

The source of truth is the portable, Rust-based task runner selected in
[ADR 0006](../adr/0006-rust-core-bootstrap-and-local-quality-gate.md):

```text
cargo xtask fmt
cargo xtask lint
cargo xtask test
cargo xtask test-core
cargo xtask docs
cargo xtask check
```

`check` is the full Rust feature/integration gate: it runs formatting, linting,
the normal deterministic Rust/Rustdoc test suite, and documentation validation. The
documentation task checks final newlines, trailing whitespace, and simple
local-relative link targets; it rejects local absolute paths and workspace
escapes, ignores fenced/inline code examples, and intentionally does not
validate anchors, external URLs, reference-style links, or every Markdown
feature. Also run `git diff --check` and inspect `git status --short` before a
commit, especially for new files.

It is not mandatory before every internal checkpoint or docs-only commit.
Follow the [harness gate boundaries](../engineering/harness.md#gate-scope-time-and-context-budget):
focused regressions/composition at checkpoints, one relevant final gate at the
completed feature, current integration evidence at merge/demo readiness.
After ten minutes, reassess rather than waiting indefinitely. An interrupted
full gate is incomplete, not green; narrower evidence cannot substitute for a
required full-feature/integration gate.

It scans source Markdown, not generated output or the ignored local HIL SDK and
build roots. Installing an optional ESP-IDF toolchain must therefore neither
become a normal Rust-gate dependency nor make the validator follow its helper
symlinks.

Run the narrowest relevant command first and report successful commands by
purpose and result, not by pasting routine compiler output. Full third-party
toolchain logs remain in ignored build directories; retain only a decisive
failure excerpt or the final artifact/status when it helps diagnose a change.
This keeps the local gate useful without making validation itself an excessive
coordination cost.

Coverage is an evidence-on-demand milestone tool, not a percentage target. No
coverage runner is installed yet, so do not claim a coverage measurement. The
early Tauri desktop probe has focused Rust adapter tests and an explicit
frontend build, but it is excluded from `cargo xtask` to keep the Rust-core
gate independent of Node/native-window tooling. Hardware remains excluded from
hooks, normal checks, and any default CI run.

## Compact local receipts (opt-in)

Choose the profile before running it. Prefer these compact receipts for the
selected final gates; they remain an explicit choice, not an automatic policy
that runs every profile for every change:

```text
cargo xtask report core
cargo xtask report native
cargo xtask report frontend
```

Core wraps exactly `cargo xtask check`. Native runs the locked offline desktop
tests then strict all-target Clippy. Frontend runs `npm ci`, build, then
`test:frontend` in the desktop directory, using the current PATH; first select
the [verified Node/npm runtime](getting-started.md#frontend-runtime-and-validation).
The wrapper does not install/select a runtime or decide which profiles your
change needs. Unselected profiles are not-run, not passed.

Each run creates a new ignored `target/cansim/validation/` directory with full
stdout/stderr logs, `receipt.tsv` and before/after Git snapshots. It prints only
the directory and completed-step status/duration. Failure/spawn errors stop the
profile, retaining later not-run rows. No automatic retry, timeout, detached
scheduler, hardware, hosted CI or native window is involved. Closing the runner
is not guaranteed to terminate descendants; inspect ownership before restarting.

Only a trailing `final` row establishes wrapper completion. An absent final row,
running/incomplete journal or failed row is not a pass. Git snapshot failure
also fails completion. HEAD, porcelain dirty state and tracked binary diff are
sampled before/after; a change makes final acceptance fail even if commands
passed. Snapshots do not hash untracked contents, freeze the checkout or detect
edits reverted between samples. Dirty runs report dirty, not verified-commit
evidence. Logs/diffs may contain private local data: no redaction or upload.
This is an observation convenience, not stronger proof than the underlying gates.

## Optional CI mirror (disabled)

The prepared workflow is
[pr-ci.yml.disabled](../../.github/workflows/pr-ci.yml.disabled). It is
intentionally inactive: free GitHub Actions minutes are needed for another
repository. To enable it, explicitly rename it to `pr-ci.yml` and review its
pins, budget and current local evidence first. Do not create an empty or
comment-only `.yml` that GitHub would report as an invalid workflow. No branch
protection or required-check setting is changed here.

When enabled, it handles PRs and pushes to main with read-only permissions,
non-persisted checkout credentials, immutable action SHAs and cancellation of
superseded runs. The Rust job reads `rust-toolchain.toml` and executes exactly
`cargo xtask check`; its cache is keyed by OS/toolchain/Cargo lockfile. A small
changed-path job gates frontend checks on desktop/frontend or CI-tooling edits,
including removals and both sides of renames. Missing Git history fails visibly
rather than silently skipping checks. Frontend uses the committed Node pin,
lockfile-keyed npm cache, `npm ci`, `npm run build` and `npm run test:frontend`.
It caches downloads, not `node_modules`.

Local checks remain the source of truth. This is a statically validated dormant
workflow, **not hosted-run evidence**. Even a future green run would not prove
native desktop windows, Windows/Linux runtime, representative performance/load,
firmware or physical hardware. It does not build/package Tauri or run HIL.
Native Rust adapter tests remain separately required when that boundary changes.

Dependabot, branch protection and required checks are separate user-controlled
repository decisions, not configured here. Dependency security updates require
their own focused review/verification; `npm ci` is reproducible installation,
not a vulnerability-free assertion. See the
[slice evidence](../plans/devops-local-gates.md).

## Cross-platform rule

macOS, Windows, and Linux are product targets. Task recipes must not assume
Bash, POSIX paths, SocketCAN, or a macOS-only tool. A successful macOS run is
not evidence that the desktop app works on Windows or Linux. Once a desktop
scaffold exists, each supported platform needs a native machine or VM check at
milestones and releases; cross-compilation is useful but not equivalent to a
native UI test.

An optional hook installer may be added later, but it must run the same local
`check` command and must not silently skip failures.

## Commit workflow

Use a short-lived `codex/<slice-name>` branch for the next meaningful slice.
Before a checkpoint commit, run its named focused tests/composition and
formatting/docs checks. Run `cargo xtask check` once at the completed deep-lane
feature/integration boundary, plus the applicable changed desktop/HIL checks;
do not repeat every profile for each checkpoint. Record any incomplete required
gate and keep feature/integration acceptance pending. Then inspect:

```text
git diff --check
git status --short
git diff --cached --check
```

The plan's evidence matrix records which acceptance claims those commands
support and what remains unproven. This is a local workflow rather than a hook
or hosted CI requirement; no physical hardware test is required to commit or
merge virtual work.
