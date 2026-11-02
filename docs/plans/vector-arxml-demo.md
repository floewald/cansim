# Vector / ARXML portable demo tracer

## Outcome and branch

User authorization2026-11-02: prepare Cansim to use a VN1640A on Windows with
an ECU definition currently available only on the user's work laptop. No ARXML,
ECU function, trace or physical access is available on this Mac. Implement the
portable integration and an honest synthetic acceptance path; actual ECU
mapping, Windows/driver and HIL acceptance remain pending.

Branch `codex/vector-arxml-demo`, separate worktree `cansim-vector-arxml-demo`,
base synchronized main `b077bdb`. This independently requested adapter work does
not depend on or merge the unreviewed UI trial, primary edits or HIL worktrees.
No push/merge or hardware operation is part of this checkpoint.

## Scope and decision

Deliver an opt-in Python command-line application `cansim-vector`, packaged
from `tools/vector-demo`, using pinned cantools for ARXML and python-can for
Vector XL I/O. This is an experimental application boundary, not a new native
provider advertised as installed. The existing Rust importer and ESP owner are
unchanged. Python here is a fixed adapter/application implementation, not
execution of scripts from imported projects or a generic runtime plugin API.
CLI -> application services/pure models -> inward ports; adapters implement
ARXML, Vector and create-new audit I/O. No UI owns transport or encoding policy.

Workflow: inspect ARXML -> create/edit a separate Cansim JSON action -> preview
complete encoded bytes and target -> rehearse through two virtual endpoints ->
explicit monitor or one-shot physical action. Import never opens hardware.
ARXML remains immutable; Cansim config binds its SHA256. A changed definition,
action or Vector selection invalidates the reviewed command token.

The first action supplies every signal explicitly and sends one whole ordinary
CAN data message. Refuse containers, multiplexed messages, E2E/SecOC and known
unsupported update-bit/multi-PDU behavior for transmit. No default zeroing of
missing signal values; padding is an explicit displayed encoder policy. Declared
periods are metadata, never an automatic cyclic sender. No CAPL, NM/UDS engine,
ECU discovery, firmware, GUI driver binding or arbitrary rest-bus execution.
Supported importer output does not certify complete AUTOSAR semantics; the
operator must confirm the selected command needs no unimplemented behavior.

## Acceptance and evidence

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Immutable ARXML supplies exact Classic/FD identity and signal encoding | Real importer -> preview -> decode fixture; wrong format/DLC, missing signal, changed hash, unsupported protection refuse | User's real matrix and multi-file resolution |
| Inspection/preview/rehearsal cannot reach physical factory | Real two-endpoint virtual composition, factory-spy refusal tests | Wire timing, ECU response or motion |
| Physical selection is explicit and reviewed | Exact serial + zero-based local channel + bitrate + FD parameters; stale token or missing review/Arm refused before open | Windows DLL and transceiver acceptance |
| Required audit precedes a single send attempt | Fault-injected storage/send tests; no retry after uncertain send; always close source | Controller completion, ECU acceptance or actuator stop |
| Monitor preserves raw and decoded facts separately | Full identity matching, bounded capture, raw reference + latest projection | Lossless/high-rate recording or clock synchronization |
| Portable handoff works without GUI | Installable package, pinned dependencies, CLI JSON errors/results, example and Windows commands | Native GUI and Windows execution |

AI/API impact: covered through the same structured CLI and importable
application services. No MCP physical capability/grant is added. Configuration,
preview, observations and dispatch receipts are structured; no screen scraping.
The headless tracer owns its own explicit session and does not attach to a
running desktop session. Native integration is a named follow-up, not parity
claimed for the current native workbench.

## Verification and stop condition

TDD for encoding/authority/lifecycle, then complete package tests including actual
cantools/python-can virtual composition. One independent read-only adversarial
review of physical target/authority/audit and unsupported ARXML semantics; close
findings once. Run core `cargo xtask check` once plus package tests and build.
No software command here may invoke the Vector driver or open physical hardware.

Windows acceptance: install Vector drivers/XL runtime, install the package in a
Python venv, run bundled rehearsal, inspect actual local ARXML, select one
supported command and compare its preview with CANoe, then separately authorized
receive and explicit single action on an isolated ECU bench. A real ECU needing
cyclic traffic, E2E, NM or diagnostics requires a new reviewed behavior slice.

## Software checkpoint evidence

- Python3.12 and3.14:37 package tests pass. Actual Cansim-owned Classic and FD
  ARXML -> cantools encoder -> two python-can VirtualBus endpoints -> decoder;
  Classic expected bytes `f4 01 01`, FD physical12.3 at byte10 becomes `7b 00`.
- Tested invalid cases: missing/extra/boolean/nonfinite/out-of-range signals,
  changed digest/target/action, wrong standard/extended/Classic/FD/length/bus,
  schema/JSON duplicates, audit-before-open and audit-before-send failures,
  expiry, known controller faults, uncertain send without retry and retained
  latest/raw failure-prefix provenance. Required audit uses create-new files.
- Independent targeted review found PDU-offset omission, unsupported mixed
  conversion and recv(0) queue-drain ambiguity. All have red-first regressions;
  follow-up identified inline conversion as another path of the same finding,
  also reproduced then refused. Referenced and inline conversion checks now
  agree; nonzero mappings are raw-only, not silently compensated by another
  encoder. The harness lesson records these reusable rules.
- Ruff lint/format pass. Python wheel built and installed; its packaged example,
  preview and rehearsal pass without PYTHONPATH/source-tree imports.
- Windows/Python3.12 bundle built with pinned win_amd64 wheels, installation
  script, example, tests and guide; ZIP integrity check passes. This validates
  packaging contents, not execution on Windows. Vector DLL/driver is not bundled.
- `cargo xtask check` passed (formatting, strict lint, core tests and338 Markdown
  documents). Offline pip resolution for Windows/cp312 succeeds using only the
  bundled wheels. Full logs are under ignored `target/vector-*.log`. No Rust,
  frontend, ESP or HIL source is changed by this slice.

## Remaining acceptance and resume action

Python 3.11 compatibility follow-up (2026-11-02): all 37 package tests and
installed CLI example/preview/rehearsal pass on Python 3.11.15 on macOS. The
bundle builder now accepts `--python-version 3.11` or `3.12` (default), selecting
matching Windows x64 wheels and the matching installer interpreter. The 3.11
ZIP passes integrity and offline Windows/cp311 dependency resolution checks.
This packaging-only checkpoint leaves application/transport behavior and
AI/API authority unchanged; Windows execution and hardware remain unverified.
Ruff, Markdown and diff checks cover the small build/docs change; the earlier
full core gate is not repeated for unchanged Rust/desktop sources.

Copy `target/cansim-vector-windows-py311.zip` for 64-bit Python 3.11, or
`target/cansim-vector-windows-py312.zip` for 64-bit Python 3.12, to the work laptop.
Use the matching bundle's `setup-windows.cmd`, then the package guide's `example`,
`preview` and `rehearse` commands. Inspect the actual ARXML there. Select the
real message, every signal value and exact VN1640A serial/channel/bitrates;
compare the preview with the working CANoe case before any physical access.
An unsupported message is a compatibility finding, not permission to bypass
validation. Windows/XL initialization, physical receive and one explicitly
permitted command need separately recorded acceptance. No ECU response or
motion is proved here. Native shared UI/API adoption is VXL2; real ECU rest-bus
behavior beyond a single static command is VXL3.
