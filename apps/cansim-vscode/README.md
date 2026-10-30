# Cansim virtual workspace validator for VS Code

This local development companion provides one explicit command, **Cansim:
Validate Saved Virtual Workspace**, for a saved local UTF-8 JSON motor workspace.
It uses the existing `cansim-cli workspace validate` operation. It does not run
on opening or saving a file, run Python or a simulation, access the desktop
session or hardware, or modify the file. Validation does not establish general
JSON/schema compatibility or authorize physical use.

## Try it locally

1. Build the CLI from the repository root with `cargo build --offline -p
   cansim-cli` (or use your own trusted compatible binary). This requires the
   existing Rust toolchain and dependencies; the extension downloads nothing.
2. Open `apps/cansim-vscode` in VS Code and use **Run > Start Debugging** to
   launch an Extension Development Host. This starts a separate VS Code window,
   not a target debugger or Cansim simulation. Packaging and installation are not
   part of this local experiment.
3. In that window's **user settings**, set `cansim.cliPath` to the absolute path
   of the trusted CLI binary, for example `/absolute/path/to/cansim/target/debug/cansim-cli`.
   Workspace settings are not accepted. Trust the workspace only if appropriate.
4. Open and save a local `.json` file as JSON, then run **Cansim: Validate Saved
   Virtual Workspace** from the Command Palette. The result appears in a VS Code
   notification. A dirty, remote, non-JSON or unsupported-encoding file is refused.

The companion checks bounded disk bytes against the editor's UTF-8 text before
and after validation; files with a BOM or another encoding are refused if they
cannot match exactly. The validator reads the path independently: a concurrent
A→B→A disk change between checks, or a change after the final check, can go
undetected. This is not an exact-content attestation. Rerun after external edits.
The process has a ten-second timeout and a 16 KiB output cap. Cancellation,
timeout and excessive output request termination; if termination cannot be
confirmed, the notification says so. The user-selected CLI is executed directly,
without a shell; select only an executable you trust.

## Tests

From the repository root, build the CLI and run:

```sh
cargo build --offline -p cansim-cli
CANSIM_CLI_TEST_PATH="$PWD/target/debug/cansim-cli" npm test --prefix apps/cansim-vscode
```

The real-CLI test is skipped when `CANSIM_CLI_TEST_PATH` is unset; the remaining
Node tests use injected processes and VS Code interfaces. These tests do not
prove interactive Extension Development Host behavior or cross-platform support.
Existing MCP validation is separate; this extension adds no MCP filesystem tool.
