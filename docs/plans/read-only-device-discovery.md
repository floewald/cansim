# Read-only device discovery checkpoint

## Outcome and boundary

Expose a list of device candidates through an application-owned discovery port,
implemented first by serial enumeration in the existing serial adapter. CLI
command: `devices serial`. Hardware need not be connected. This is an A2/R4
discovery subset; it does not identify a gateway or implement a generic CAN
transport, Vector integration or a new plugin framework.

The generic application model holds a provider key, opaque endpoint and optional
reported USB metadata. A provider without USB metadata uses the same port.
No candidate has inferred ECU role, firmware identity, CAN capability or TX
authority. Endpoint and USB serial number are not permanent unique device IDs.
Two boards sharing a serial number remain two candidates; ambiguous identity
never selects a board automatically.

## Scope and constraints

- Provider port has enumeration only: no connect, probe, configure or send.
- Application sorts exact endpoints, rejects blank/duplicate endpoints and
  refuses more than 256 candidates instead of returning a truncated success.
- Empty inventory differs from provider failure. Missing metadata stays absent.
- Serial adapter reuses locked `serialport` 4.10.1 with default features off.
  Do not enable `libudev`: that library's Linux libudev enumeration branch can
  probe/open serial8250 ports. Current Linux sysfs, macOS IOKit and Windows
  metadata enumeration paths are the supported passive intention. Future
  feature/dependency changes must recheck that boundary.
- The pinned Linux sysfs branch can panic on unreadable `/sys/class/tty`.
  Catch an enumeration panic at the adapter boundary in normal unwind builds
  and return provider-unavailable, never empty success. Do not replace global
  panic hooks. Abort-on-panic builds cannot provide this recovery guarantee.
- No USB vendor/product allowlist: all OS-enumerated serial candidates are
  listed, not labelled ESP/CAN solely because of their USB-UART chip.
- CLI escapes externally reported strings so metadata cannot forge new rows
  or terminal control sequences. Parsing rejects extra options/unknown providers.
- No UI change, auto-connect, capability handshake, saved bindings, automatic
  reconnect, hotplug watcher, role assignment or physical action.
- Future Vector provider uses its driver/SDK behind this boundary only after
  exact device/OS/API support is selected. This is not promised on macOS.

## Acceptance and evidence matrix

| Claim | Evidence / closest near miss | Still unproven |
| --- | --- | --- |
| Application boundary is not ESP-specific. | Fake serial and non-USB vendor providers return the same inventory type; no serial library dependency in application. | Real second-provider SDK integration. |
| Candidate identity is honest. | Duplicate/missing USB serial numbers preserved across distinct endpoints; changed endpoint is a new snapshot, no automatic matching. | Stable physical device identity, ECU role or firmware. |
| Results are bounded and failures explicit. | Empty versus backend failure; exact limit and limit+1; duplicate/blank endpoint rejected. | OS enumeration completeness and hotplug races. |
| Serial mapping preserves reported metadata without probing. | Adapter unit tests over supplied `SerialPortInfo` values, unknown/non-USB cases and provider error; inspect pinned enumeration code. | Native Linux/Windows execution; real ESP identity and unplug/replug. |
| CLI lists rather than receives/transmits. | Parser/rendering tests for `devices serial`, unknown provider/extra options and control-character escaping; macOS no-HIL listing sanity check if allowed. | Native desktop device chooser or CAN reception. |

One read-only reviewer examines boundary/safety/identity risks and stops at
actionable findings or PASS. TDD at application, adapter mapping and CLI layers.
Focused tests and checkpoint diff check; one final `cargo xtask check`. No
frontend or firmware tests are needed because those surfaces remain unchanged.

Branch: `codex/read-only-device-discovery`.

## Progress and evidence — 2026-10-06

- [x] Application discovery port and validated inventory, serial metadata
  provider and strict CLI listing implemented without new dependencies.
- [x] Red-first application (5), adapter (2) and CLI (3) tests pass. They cover
  bounds, identity ambiguity, missing metadata, empty/error/panic results,
  provider independence, argument refusal and external-string escaping.
- [x] One independent review found the pinned Linux enumeration panic. The
  narrow repair and regression passed the same-finding reviewer follow-up.
- [x] Pinned feature-tree inspection confirms serialport default features off.
- [x] Native macOS no-HIL listing succeeds: ten system/Bluetooth serial endpoints,
  including `cu`/`tty` aliases. This is not ten physical devices or CAN proof.
- [x] Getting-started, architecture, backlog and harness lesson updated.
- [x] Final backend gate: `cargo xtask check` passed, including formatting,
  linting, backend tests and 105 Markdown files' whitespace/local links.

Delivery uses a scoped commit and push on the branch above; the final handoff
reports the actual commit and remote outcome. No merge to `main` is included.

No UI, firmware, handshake, port opening or hardware action was performed.
Native Windows/Linux execution, actual ESP metadata, unplug/replug behaviour and
Vector SDK support are still unproven. Next integration options are a generic
Hardware-view candidate chooser or a bounded Vector SDK inventory spike after
selecting the exact device/OS; neither implies automatic connection or arming.
