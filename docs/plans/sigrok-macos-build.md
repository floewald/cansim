# Native Mac sigrok setup

Base: `e09e7e2a951e8b88728bba86d10301b742049b82`, synchronized main after
[PR #19](https://github.com/floewald/cansim/pull/19).
Branch: `codex/sigrok-macos-build`.

## Outcome and boundaries

Build native ARM64 PulseView, libsigrok, libsigrokdecode and sigrok-cli for the
operator's later UART measurement. The user authorized setup/dependency
installation; no device scan, analyser firmware upload, ESP open/reset/flash,
physical capture or actuator action is authorized by that request.

The sibling PulseView checkout is clean and equals freshly fetched upstream
master at `af02198741b4e57c9f9b796bd5e6c0f2ae9f2f2b`; it needs no update.
Builds, downloaded official sources, installed sigrok prefix and logs live
under ignored `target/cansim/`. Homebrew supplies missing build dependencies;
do not change shell startup files or install sigrok system-wide.

| Acceptance | Evidence | Unproven |
| --- | --- | --- |
| Native binaries/libraries build and locate correctly | Build logs, executable architecture and no-scan version/help | Actual GUI rendering or USB capture |
| UART decoder works without hardware | Small generated UART fixture, decode known bytes and invalid near miss | Electrical ratings or real edge quality |
| Operator can start the prepared tool without global discovery | Existing helper contract plus local prefix wrapper | Actions subsequently selected in GUI |
| Likely FX2 support is prepared, not assumed | Driver availability/firmware preparation from official sources | Actual unit identity/runtime upload/capture |
| Setup is resumable and documented | Exact source revisions, commands and guide update | Portable standalone app/release artifact |

Focused build/offline checks, helper regression and Markdown/diff gate only;
no unchanged Rust-core/full frontend gate. One targeted review if launcher
behavior changes: hidden discovery, source/runtime paths and false readiness.

## Resumption

Software setup complete; no hardware opened. Preserve the local installation
and logs rather than restarting completed components. See the
[setup receipt](../../hil/docs/sigrok-macos-setup.md) and
[operator guide](../../hil/docs/logic-analyser-getting-started.md).

## Verification receipt

Tested code: `bfe425501f0ce930cb8752cc80b026cd0b89de12`; both focused contracts
rerun PASS at that commit. Subsequent verification receipts change Markdown only.

- Installed missing Homebrew dependencies; libsigrok/C++ bindings,
  libsigrokdecode, CLI, PulseView and FX2 firmware build/install PASS under the
  ignored local prefix. Exact source/runtime versions are in the setup receipt.
  Both executable architectures are native ARM64; sibling PulseView stays clean.
- Restricted Libtool configure initially failed after a denied command-length
  query left an empty limit. Explicit conservative configure cache value plus
  component rebuild fixed that build failure without upstream source patches.
- `bash hil/host/tests/analyser-tools-contract.sh` PASS: fake tool lookup,
  no execution during check, guarded launch argv, failure propagation and
  local-prefix preference. Added preference test failed before implementation.
- `bash hil/host/tests/analyser-offline-contract.sh` PASS: two generated UART
  sequences decode exactly at 2 MHz/115200 8N1, survive native `.sr` save/reopen,
  and distinguish D0/D1. Relative CLI override failed before repair and now
  passes even with no sigrok-cli on PATH.
- `QT_QPA_PLATFORM=offscreen .../pulseview -D -c -V` exits 0 and reports Qt,
  Python, UART decoder, demo/FX2 drivers and the prepared firmware search path.
  Three-second offscreen demo window remains alive until its own process is
  terminated; no physical driver selection/scan.
- One focused review PASS after P2 closure: absolute resolution prevents a
  relative CLI override from testing a different PATH executable. No second
  broad review or unchanged Rust-core suite.

- Shell syntax and whitespace checks PASS; `cargo xtask docs` PASS
  (152 Markdown files). No repeated unchanged product test suites.

No real analyser recognition, input-rating verification, physical
capture, native desktop visual acceptance or startup root-cause repair claimed.
Next at home: confirm analyser identity/electrical ratings and probe mapping,
then explicitly authorize the single paired measurement with servo off.
