# Local quality gate

## Principle

Every contributor must be able to validate a change locally before committing.
GitHub Actions are optional later mirrors of the local gate, not a requirement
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

`check` is the pre-commit standard: it runs formatting, linting, the normal
deterministic Rust/Rustdoc test suite, and documentation validation. The
documentation task checks final newlines, trailing whitespace, and simple
local-relative link targets; it rejects local absolute paths and workspace
escapes, ignores fenced/inline code examples, and intentionally does not
validate anchors, external URLs, reference-style links, or every Markdown
feature. Also run `git diff --check` and inspect `git status --short` before a
commit, especially for new files.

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
Before committing, run the narrow relevant tests, `cargo xtask check`, and any
explicit desktop/HIL check changed by that slice. Then inspect:

```text
git diff --check
git status --short
git diff --cached --check
```

The plan's evidence matrix records which acceptance claims those commands
support and what remains unproven. This is a local workflow rather than a hook
or hosted CI requirement; no physical hardware test is required to commit or
merge virtual work.
