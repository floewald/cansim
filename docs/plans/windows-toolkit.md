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

### First laptop feedback repair

Resume the same unmerged delivery branch at `d3ef14c`; this repairs the delivered
toolkit rather than introducing a native Vector provider. The supplied synthetic
metadata example reproduces rejection in both Cansim and cantools 45.1.2. Its
unique-caption control imports. The original private ARXML remains unavailable.

Deep-lane scope: safe ARXML compatibility diagnostics and regression; strict,
non-activating XL discovery/readiness; offline setup with an explicit interpreter.
Do not deduplicate imported XML, change physical authority, install drivers,
activate channels or claim actual ECU compatibility. Existing input bytes and
SHA256 binding remain authoritative. Bounds remain unchanged; no load/performance
claim. One targeted read-only review covers failure classification, privacy and
installation/discovery side effects before the final package gate.

AI/API impact: covered by CLI JSON codes, stages and next steps. A separate
`doctor` report omits hardware identities; explicit local `devices` retains them.
Neither check grants control. The native owner/MCP surface is unchanged.

| Acceptance | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Repeated metadata rejects safely; unique captions import | Supplied synthetic fixture through both real parser layers, original bytes unchanged; conflicting CAN definitions also reject | Private-file schema validity and ECU mapping |
| Parser failures expose no source names or raw exceptions | CLI error regression including underlying parser diagnostics | Successful catalogues/captures remain private operator data |
| Runtime missing, discovery error and zero channels differ | Pinned ctypes structures plus fake XL I/O through real CLI; open/get/close only | Work-laptop XL runtime/driver health |
| Setup accepts explicit compatible Python without launcher | Version/bitness checks before creating venv; Windows process tests for explicit and launcher routes; existing venv refusal | Corporate installation policy |
| Corrected downloads contain the fixes | Windows offline installation/rehearsal and package manifests | Physical bus, native Vector integration and ECU control |

Final gates: package Python tests, setup/assembly contracts, Ruff, docs/diff;
Windows build plus extracted-folder checks for corrected downloads. Reuse the
unchanged Rust/native implementation evidence below; no physical access.

Local checkpoint:49 Vector/package tests pass on Python3.11, with one Windows CMD
process test skipped on macOS; three assembly contracts pass, Ruff and docs/diff
pass. The red-first tests exposed the former missing error codes/raw diagnostics,
concealed discovery failure and absent explicit-interpreter route before repair.
The supplied repeat/unique fixture reproduces in both actual parsers; this
establishes the rejection mechanism, not private-input compatibility. Targeted
read-only review passed with no P1/P2 findings. Windows subsequently passed all50
tests, the actual isolated offline install from the built wheel in a folder with
spaces, installed preview/rehearsal and existing-environment/wrong-ABI refusals.

Windows run41497887993 passed all50 tests, the actual explicit-interpreter offline
install and installed-wheel preview/rehearsal, plus the frontend gate. It then
failed before Rust compilation because the hosted image's existing toolchain
conflicted at `cargo-clippy.exe`. The first isolation edit used an unavailable
workflow context and was rejected before a job started (run41498360793). The
corrected workflow sets `RUSTUP_HOME` through the initialized runner environment.
[Run41498518090](https://github.com/floewald/cansim/actions/runs/41498518090) at
`84eef5815295fdf8d56defd4f7bdc9d383033b78` passed every stage: Python and frontend
checks, CLI/MCP build/tests, native build/startup, runtime dependencies, packaged
shared-owner MCP and both extracted-folder panel rehearsals. Both ZIPs passed
local integrity checks and all1,244 file hashes; executables match across editions.
No physical test ran.

Corrected full-tool editions are in the
[new private review download](https://github.com/floewald/cansim/releases/tag/untagged-afeae98c8f801e3216a9).
All three release assets were downloaded again; their checksums match the built
artifacts and both ZIP/member manifests passed again. The desktop ZIP SHA256 is
`f9f3a73c7ab5c306917e1516b5f43ee3263f89bd8925fb7274015874139ee242`;
the VS Code ZIP SHA256 is
`ed9e7b50cf818f3bee645539802c7f7aa5b6d7838ecae4a69b150ae8aa5a9d7b`.
The previous release remains intact. Repeated metadata paths remain unsupported
with a safe diagnostic: private-file compatibility, driver repair and ECU/HIL
acceptance are still open. Do not label the original ECU workflow unblocked or
strip metadata without a separately validated compatibility approach.

### Earlier toolkit delivery

The previous delivered source checkpoint is `d76defb150b671f2f6a75b883a8372fc5ea2f2f5`.
The [final Windows job](https://github.com/floewald/cansim/actions/runs/41486800159)
passed all stages. Both editions are uploaded to the private
[Windows toolkit draft release](https://github.com/floewald/cansim/releases/tag/untagged-deac7b691c422e60fdb4).
All three assets were downloaded again from that release and match the Windows
artifacts byte for byte; ZIP/member hashes and PE dependencies passed again.
Download delivery is complete. Resume with the user's laptop walkthrough or a
separately scoped native Vector provider slice; do not repeat this packaging job.

Local reference frontend build and full regressions passed, including client
configuration/grant preservation. Core integration passed (920 test executions),
all 135 native desktop tests passed, and native/automation strict Clippy passed.
Three packaging tests, Ruff, docs and diff checks passed. The Git conversion
regression was red before the ARXML byte-preservation fix and green afterward.

The actual-process MCP composition covers the same owner instance/revision,
owner/client grant intersection, mutation, revocation and retained owner after
detach. The final Windows job exercised it against the extracted release EXE.
Targeted packaging review and the static-runtime follow-up have no open findings.

Windows evidence includes the full frontend and MCP suites, 37 Vector software
tests on Python 3.11, three package contracts, both relocated-folder Python →
native CLI rehearsals, real packaged shared-owner MCP access and native window
startup/close. `dumpbin` verified all three EXEs need no separate Visual C++
runtime DLL. Downloaded artifact ZIP checksums and all 1,219 manifest file hashes
passed locally; a second PE import inspection confirms that runtime fix.

No interactive Windows/Copilot walkthrough, work-laptop policy acceptance,
ARXML/ECU compatibility or physical behavior is claimed. The Vector CLI remains
separate from native Run and physical MCP. The system WebView2 runtime is still
required. Main and original UI/Vector/HIL worktrees are unchanged; the primary
worktree retains its two modified HIL documents and untracked PulseView config.

### Windows checkout finding

First Windows run 41481365821 built frontend/CLI/MCP but failed the ARXML bridge
fixture builder's LF-specific anchor. Git's Windows CRLF conversion reproduces
that failure locally and would also change the packaged demo's pinned ARXML
digest. `.gitattributes` now preserves ARXML bytes on every platform. A real Git
filter regression was red before the fix and green after it; both LF and CRLF
ARXML remain byte-exact while ordinary text still follows `core.autocrlf`.
No parser normalization or imported artifact transformation is introduced.
The next Windows run must pass the original bridge test and packaging gates.

Run 41483189546 passed every Windows build/test/package gate, including real
native window startup, both extracted-folder rehearsals, 37 Vector tests and
the packaged shared-owner MCP regression. Downloaded ZIPs and all 1,219 manifest
file entries matched their hashes; both editions contain identical executables.
Post-build PE inspection nevertheless exposed `VCRUNTIME140.dll` imports in
the CLI/MCP binaries (the Tauri desktop already includes that runtime). This
could prevent AI access on a laptop without the Visual C++ redistributable.
The portable CLI/MCP build now links its CRT statically with an explicit Windows
target. A new Windows `dumpbin /DEPENDENTS` gate rejects separate VC runtime
dependencies before packaging. Final run41486800159 passed this gate and all
execution checks. The earlier artifacts are retained as diagnostic evidence;
the release uses only the final `d76defb` binaries.
