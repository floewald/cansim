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

Coverage is an evidence-on-demand milestone tool, not a percentage target. No
coverage runner is installed yet, so do not claim a coverage measurement.
Desktop/UI tests and hardware commands are also intentionally absent: they will
be added only with their corresponding UI/HIL slice. Hardware is excluded from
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
