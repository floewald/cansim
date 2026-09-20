# Local quality gate

## Principle

Every contributor must be able to validate a change locally before committing.
GitHub Actions are optional later mirrors of the local gate, not a requirement
for everyday development and not a source of truth that consumes the project's
limited hosted minutes.

## Current documentation-only gate

There is no application or test runner yet. Before committing documentation,
run the checks that genuinely exist:

```text
git diff --check
git diff --cached --check
git status --short
```

Review every changed and untracked Markdown file, including its local links.
`git diff --check` catches whitespace errors; it does not validate Markdown
semantics or links. Do not claim that a nonexistent `just check`, Rust test,
desktop test, or CI workflow passed.

## Gate required with the first scaffold

The first Rust/UI scaffold must add one portable command surface and make it
the local source of truth. F6 will choose its implementation; the logical
commands must include:

```text
fmt         formatting check or formatter
lint        static analysis and type checks
test        normal deterministic test suite
test-core   deterministic domain and integration tests
test-ui     deterministic UI/component flows
coverage    coverage report for the deterministic suite
docs        Markdown formatting and internal-relative-link checks, without network access
check       formatting, lint, normal tests, and docs; excludes coverage/hardware
hardware    explicitly opt-in ESP32/HIL validation
```

`check` is the pre-commit standard: it runs formatting, linting, the normal
deterministic test suite, and documentation validation. `coverage` uses that
same deterministic suite to produce a measurement; run it whenever a slice's
acceptance criteria or a milestone requires coverage evidence. A future
`check-fast` may support the inner loop, but it must never replace `check` as
the claimed quality gate. Hardware is excluded from hooks, normal checks, and
any default CI run.

## Cross-platform rule

macOS, Windows, and Linux are product targets. Task recipes must not assume
Bash, POSIX paths, SocketCAN, or a macOS-only tool. A successful macOS run is
not evidence that the desktop app works on Windows or Linux. Once a desktop
scaffold exists, each supported platform needs a native machine or VM check at
milestones and releases; cross-compilation is useful but not equivalent to a
native UI test.

An optional hook installer may be added later, but it must run the same local
`check` command and must not silently skip failures.
