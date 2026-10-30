# VS Code companion: validate a saved virtual motor workspace

Branch `codex/vscode-workspace-validation` from synchronized main `85994b1`
(PR141). The user asked whether VS Code extensions/editors and debugging could
help while the UI review and probe wait. This is a narrow, software-only
companion tracer, not a debugger or an embedded editor.

## Outcome

Offer one explicit VS Code command to validate the active **saved local JSON
file** as the existing virtual `motor-target-v1` workspace using the real
`cansim-cli workspace validate --input PATH` operation. Display the validator's
result or a clear unavailable/error result in VS Code. Require a saved file so
buffer and disk are not silently conflated; do not save automatically, execute
Python, start a simulation, connect to the Cansim desktop owner or hardware,
start a debugger or modify a project. Other document types remain unsupported;
a failed validation is not proof a file is unsafe or a general schema check.

The executable is selected by the user in machine/user scope, not supplied by
workspace settings; execute directly with argument array, no shell. Workspace
trust and local-file requirements, cancellation/time/output bounds and no
implicit invocation are explicit. The extension and the repository CLI do not upload the document; an arbitrary
user-selected executable must be trusted and could behave differently. Do not
use a bundled binary, auto-download tools, parse unstable CLI
error text into invented field diagnostics, or call an untrusted project script.
Report missing executable, nonzero exit and uncertain termination honestly.

AI/API impact: editor gesture only; existing CLI and MCP validation already
expose the underlying application semantics. This is not an MCP filesystem
operation and must not change owner, state or permissions. It is an initial
companion experiment; packaging, distribution and further editor/debugger
integration remain separate decisions.

## Evidence

TDD tests for command registration/admission, valid and invalid actual CLI
results, saved/local/trust refusal, arguments with spaces, executable selection,
no shell/interpolation, no automatic execution, timeout/error bounds and stale
results. Exercise the real native validator in a software-only fixture; use
fake external process only where needed to test timeout/failure. One independent
review focuses execution trust, accurate saved-file identity and authority.
Run relevant Node and venv/native CLI checks, docs/diff validation. Interactive
VS Code extension-host acceptance remains separately reported if unavailable.

## Implementation and review checkpoint

The locally runnable extension registers one explicit command. It requires a
trusted workspace, a saved local JSON editor, and a user-selected absolute CLI
path; it starts the executable with a fixed argument vector and no shell. The
active document and a bounded, non-symlink regular-file read are checked before
and after validation; later requests and editor changes suppress stale results.
The independent CLI reads the path itself, so pre/post checks cannot detect a
concurrent A→B→A change or changes after the final check. This is explicitly
not exact-content attestation. The extension does not initiate network requests;
a user-selected executable remains independently trusted.

Independent review found the external disk-change race, FIFO-open blocking,
uncertain child termination and ignored launch-configuration gaps. Repairs
and regressions cover those cases and review passed. The exact local extension
host launch config was force-added because the repository ignores `.vscode/`.
With the reference Python virtual environment and Node runtime on PATH, building
the actual `cansim-cli` and running the extension's 12 Node tests passed,
including valid/invalid real CLI calls, paths with spaces, permissions,
replacement/races, timeout and bounded output. No interactive extension-host,
platform portability, debugger or physical validation is claimed.
