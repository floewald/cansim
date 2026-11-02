# Windows desktop and Copilot toolkit

## Authorized outcome — 2026-11-02

Deliver the current Cansim desktop, MCP executable, CLI, editable Python panel
examples and Vector tools together, plus a second package for VS Code/Copilot
with the same binaries and the exact source snapshot. The previous adapter-only
ZIP did not meet this user outcome. Publish the two review builds to the same
private GitHub repository; no merge to main or hardware operation is needed.

`codex/windows-toolkit` starts from synchronized main `b077bdb`. It combines the
explicitly requested current UI (`b4fdecc`) and Vector package (`c938cb6`) through
merge commits in a separate worktree. Conflicts were additive documentation
sections; both tracks remain present. Original UI, Vector, HIL and primary user
worktrees remain untouched. This is an explicit integration exception for one
downloadable outcome, not silent stacking of unrelated changes.

## Boundaries and acceptance

- Windows x64 release binaries: `Cansim.exe`, sibling
  `cansim-automation.exe`, and `cansim-cli.exe`. The desktop opens the fresh
  Bench/Run UI. No Node, Rust or Python is needed to launch desktop/MCP; the
  system WebView2 runtime is required. Binaries are an unsigned private trial.
- Copilot package includes a VS Code workspace, process tasks for launching,
  explicitly generating/validating a Python panel, source snapshot, and MCP
  setup directions. Python authoring and Vector CLI use Python 3.11.
- MCP attaches to the same desktop virtual owner with explicit access enabled
  by the user. Export the appropriate generic or VS Code configuration. No
  credentials in packages, no default independent session, no automatic grant.
- Include the Python 3.11 offline Vector tools and guide in both packages.
  They remain a separate experimental CLI owner; this checkpoint does not
  invent a native Vector provider or physical MCP controls. Actual work-laptop
  ARXML, ECU behavior, XL driver and HIL acceptance remain pending.
- Build on one bounded Windows runner for real Windows binaries and software
  execution checks. General hosted CI stays disabled. This packaging workflow
  runs only on this delivery branch or explicit dispatch; it has no release,
  hardware or repository-write permission.

AI/API impact: package the existing shared-owner API and its real binary;
the client format changes presentation only. Authoring tasks produce inert
JSON through the existing generator and validator. Physical authority, raw
evidence and storage formats do not change.

| Acceptance | Evidence / near miss | Unproven |
| --- | --- | --- |
| Extracted runtime contains Windows binaries and sibling MCP | PE architecture checks, manifests, launch and stdio smoke from relocated folder | Work-laptop policy and interactive usability |
| Copilot files invoke those binaries and existing authoring path | JSON/task contracts, real Python -> native CLI validation | User's Copilot subscription/policy and end-user chat |
| AI export preserves endpoint, args and token without widening permission | Format conversion regression; reject malformed config | Physical MCP intentionally absent |
| Combined source remains consistent | Core, native and frontend gates; Windows package checks | ECU/wire/actuator behavior |
| Download equals built artifact | SHA256 manifest, upload/download comparison | Signing/product release acceptance |

One targeted review covers packaging provenance, shared-session/credential
handling and Windows assumptions. Close findings before handing off. Keep
platform failures and pending checks distinct from passed gates. Do not ship a
source-only ZIP as though it contains the requested Windows executables.

## Checkpoint

Packaging implementation is prepared. Local reference frontend build and full
regressions pass, including client-format grant preservation. Packaging PE/
workspace tests and Ruff pass. A new actual-process MCP composition test passes
against the real background owner: same instance/revision, all owner/client
grant combinations, mutation, revocation and retained owner after detach.
The targeted review's missing packaged-attachment check is addressed by running
that same test against the extracted EXE on Windows; closure awaits that job.
Local core integration passed (920 test executions), all135 native desktop tests
passed, and native/automation strict Clippy passed. Windows artifacts and runtime
checks remain pending. Next: run the branch-scoped build, resolve platform findings,
verify/download artifacts, upload both ZIPs and provide direct links.

### Windows checkout finding

First Windows run41481365821 built frontend/CLI/MCP but failed the ARXML bridge
fixture builder's LF-specific anchor. Git's Windows CRLF conversion reproduces
that failure locally and would also change the packaged demo's pinned ARXML
digest. `.gitattributes` now preserves ARXML bytes on every platform. A real Git
filter regression was red before the fix and green after it; both LF and CRLF
ARXML remain byte-exact while ordinary text still follows `core.autocrlf`.
No parser normalization or imported artifact transformation is introduced.
The next Windows run must pass the original bridge test and packaging gates.

Run41483189546 passed every Windows build/test/package gate, including real
native window startup, both extracted-folder rehearsals,37 Vector tests and
the packaged shared-owner MCP regression. Downloaded ZIPs and all1219 manifest
file entries matched their hashes; both editions contain identical executables.
Post-build PE inspection nevertheless exposed `VCRUNTIME140.dll` imports in
the CLI/MCP binaries (the Tauri desktop already includes that runtime). This
could prevent AI access on a laptop without the Visual C++ redistributable.
The portable CLI/MCP build now links its CRT statically with an explicit Windows
target. A new Windows `dumpbin /DEPENDENTS` gate rejects separate VC runtime
dependencies before packaging. Re-run the full Windows job before delivery;
the previously green artifacts are retained as evidence, not the final download.
