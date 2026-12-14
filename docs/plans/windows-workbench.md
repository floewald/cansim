# Windows x64 workbench

Branch `codex/windows-workbench` starts at synchronized main `13a90b8afecf9005022608ec8a018328b9265b3e`.
The goal is to build the desktop, CLI and automation programs for Windows and
keep the virtual Door project usable after checkout and relocation. Installer
distribution, signing, native hardware access and driver support are separate.

| Claim | Check | Near miss | Still unproven |
| --- | --- | --- | --- |
| Git preserves the Door manifest and source fingerprints | Check real Git exports with automatic CRLF conversion on and off, run the CLI on the moved folder, compare trace fixtures | A one-byte change must still fail SHA-256 verification | External tools editing the project |
| Windows desktop finds the editable example beside its executable | Test a moved kit in a path containing spaces and non-ASCII text | A missing project inside an existing kit must not load a different copy | Native WebView2 rendering |
| The Windows target builds without Unix-only assumptions | Cross-compile the programs, check Windows lint, run local core, native and frontend checks | Unix builds retain private directory permissions and Python 3 commands | Native Windows runtime, local Python setup and peripherals |

AI/API impact is **no product capability change**. The project loader still
checks exact file bytes for the same application operations. Explicit user
selection, access grants and MCP permissions stay unchanged. Building the
automation executable does not test a client connection on Windows.

## Reproduction and review

With `core.autocrlf=true`, the unmodified checkout changed four digest-bound
files and the CLI rejected `bench.json`. With conversion off, the same run
reported LockState 2 and a one-byte modification to `panel.py` was rejected.
The Windows strict lint gate also exposed a Unix-only mutable binding. A
relocated Windows executable previously pointed to the build machine's example.

Review the new checkout rules and example lookup for accidental acceptance of
changed bytes or silent switching to an unrelated project. Stop when both
checkout modes pass and the edited-file and missing-project cases fail closed.

## Local verification on 2026-12-14

- Before the fix, the Git fixture failed with automatic CRLF checkout and
  the relocation test chose the builder's directory. The updated Git test,
  macOS bundle regression and moved Windows kit test all passed. Both checkout
  modes produced LockState 2 in the host CLI and rejected a one-byte edit.
- Simulated CRLF text writes changed the generated servo and panel bytes.
  Both matched the original golden files after setting explicit LF output.
  Only the reviewed Python source digest changed in the Door manifest.
  Six Python authoring tests passed.
- The scoped review found no relaxation in the loader. A present but
  incomplete kit fails at its own path. Arbitrary project files remain subject
  to exact digest verification and opening a kit does not execute Python.
- The clean Node 24.21.0 and npm 11.19.0 install, build and frontend suite
  passed on macOS, as did 159 desktop tests and strict desktop lint.
  The full core gate passed with 1,107 tests and 398 Markdown files.
- With Rust 1.96.1 and LLVM-MinGW 20261202, Windows x64 strict workspace
  lint and the release build passed for `x86_64-pc-windows-gnullvm` with
  `tauri/custom-protocol`. PE inspection showed the GUI desktop and two
  console programs need the matching runtime files. Keep `libunwind.dll`
  and `WebView2Loader.dll` with this cross-build.
- No Windows hardware was available for native testing. The Windows build
  was cross-compiled on macOS.
- Native Windows startup, MSVC compilation, WebView2 rendering, Python on
  Windows, serial devices, and a real MCP client session are still open.
  Follow the [Windows smoke test](../development/getting-started.md#windows-x64-development-and-virtual-smoke-test)
  on a Windows machine. No hosted CI or physical run was used.
