# Logic-analyser tooling and operator preparation

Base: `4d48a8b01ca0b07fe2a103848af15cac13729e0a`, synchronized `main` after
[PR #18](https://github.com/floewald/cansim/pull/18).
Branch: `codex/logic-analyser-preparation`.

## Bounded outcome

Prepare the existing Mac/PulseView checkout and a beginner guide for the paired
UART startup investigation. Add a small no-scan launcher/check helper, not a
new capture framework. No ESP/analyser access, firmware/control changes,
automatic dependency installation or weakening of startup faults.

| Acceptance | Evidence / near miss | Unproven |
| --- | --- | --- |
| Existing parent checkout stays untouched | Git inspection before/after; out-of-source CMake probe | Successful native build |
| Tool check does not execute hardware frontends | Fake executable contract test; missing tool returns unavailable | Real analyser discovery |
| GUI practice avoids global scan/session restoration | Fake launcher argv assert `-D -c -d demo`; empty launch `-D -c` | Native GUI / decoder operation |
| Unsupported actions refuse without launch | Unknown command and extra argument tests | External app behavior after operator interaction |
| Instructions preserve electrical/timing/evidence boundaries | One focused source/safety review; Markdown/diff check | Pin ratings, waveform completeness and byte origin |

TDD for helper behavior; focused shell tests and docs/diff gate only. No repeated
Rust-core suite for this external-tool/docs slice. The review covers hidden
discovery, pin direction and invalid timing/completeness claims, not UI styling.

## Inspected tooling

Parent checkout `../pulseview` is clean at
`af02198741b4e57c9f9b796bd5e6c0f2ae9f2f2b`. Native Mac is ARM64; Homebrew,
CMake and C/C++ compiler exist. `sigrok-cli`, `pulseview`, `pkg-config`, Automake
and SWIG were not on the inspected PATH; Qt, glibmm and libsigrok libraries
were not found in the inspected Homebrew installation.

Out-of-source configuration with decoding enabled failed at missing pkg-config
/ libsigrok C++ bindings. Local log:
`target/cansim/pulseview-configure-probe.log`. This is a useful prerequisite
failure, not a compiled/usable tool. The parent source remained clean.
Global Homebrew dependency installation awaits the user's choice; no security
override or hardware discovery is part of preparing the build.

The checked-out `main.cpp` creates the device manager before `-V` output.
Its default is global scan; `-D` disables it, and `-c` prevents session restore.
`-d demo` selects only the synthetic driver. Check/launch must not casually run
bare `pulseview --version` or assume starting the GUI is passive.

The product page confirms eight channels and a 24 MHz maximum sample-rate label,
not this unit's exact driver or safe probe input range. Do not infer those from
its USB 5 V supply specification. The next experiment remains gated by the
[measurement procedure](../../hil/docs/startup-uart-measurement.md).

## Handoff

Operator guide and helper are implemented. Native build, UART-decoder availability, analyser identity and
electrical ratings remain separate checks. Full startup cause remains open;
do not re-create the existing original capture or permanent regression slice.

## Verification receipt

Tested code: `67be3af3e0d46d5dc33689f9b1658e462ea2de9a`; focused contract
rerun PASS at that commit. Subsequent handoff receipts change Markdown only.

- Initial contract failed with the absent helper (exit 127), then passed after
  implementation. Unknown actions/extra arguments refuse without launch;
  missing PulseView is unavailable, and absent CLI is optional.
- Deliberately removing the no-scan flag exposed a weak assertion on this
  Mac's Bash 3.2. Assertions now explicitly fail: the same mutation gives
  `FAIL: demo argv changed` (exit 1), then restored code passes.
- A fake frontend printing correct arguments but exiting 17 exposed stdout
  comparisons masking launch failure. Success is now checked separately;
  the mutation gives `FAIL: demo launch failed`, and both launch paths test
  propagation of exit 17. Restored focused contract passes.
- One fresh-context source/safety review PASS, with its focused P2 closure
  confirming the corrected exit handling. No second broad review.
- Shell syntax and diff whitespace checks PASS. `cargo xtask docs` PASS
  (150 Markdown files); no repeated Rust-core suite for this scope.
- Unchanged host bench builds offline and its help path works without opening
  hardware. The real executable-location check correctly reports PulseView
  unavailable (exit 1). Native CMake configuration fails at the documented
  missing prerequisites; parent source remains clean.

No dependencies installed, hardware scanned, UART opened, waveform captured,
firmware changed or startup cause resolved. Next: obtain dependency-install
permission and build the tool, then perform operator-gated probe/capture
preflight at home. Fake frontends prove helper behavior, not native application
or electrical behavior.
