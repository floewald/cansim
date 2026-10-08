# Passive ESP recording and offline fixture — 2026-10-08

## Scope and provenance

User-confirmed isolated bench: gateway `/dev/cu.usbserial-0001`, motor ECU
`/dev/cu.usbserial-6`. Both OS endpoints reported Silicon Labs CP2102 USB VID:PID
`10C4:EA60` and USB descriptor serial number `0001`. This is distinct from their
macOS port names; it cannot distinguish gateway/ECU roles. Those roles come from
the verified physical setup, not automatic USB metadata matching.

Revision `e7c6fdf`, clean before capture; branch `codex/esp-capture-regression`.
No serial holder was reported before capture. Only the gateway was opened;
the ECU remained powered but its USB port was not opened. No flashing, Arm,
target, Disarm or CAN command was issued. The host wrote one receive-side
capability request. This recording observes ECU CAN traffic, not physical TX
initiated by Cansim.

## Capture and reopen

```sh
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 \
  --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 \
  --duration-ms 5000 --record target/cansim/esp-stream-2026-10-08-01 \
  --recording-id 10801

cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 \
  --input target/cansim/esp-stream-2026-10-08-01 --limit 8
```

The authorized hardware-access capture succeeded and closed serial before
finalization. Offline inspection opened no device. The full artifact remains
ignored under `target/cansim/`; it is not a CI prerequisite.

| Observation | Result |
| --- | --- |
| Source scope | Adapter 1, channel 0, boot 3776699135, configuration 1 |
| Reported profile | Classic CAN, 500000 bit/s; CAN FD unsupported |
| Bounded run | 59 facts: 1 capability, 58 Classic data frames |
| CAN IDs | Standard `0x101` motor status, `0x102` heartbeat |
| Diagnostic concerns | 0 retained; no TX accepted/terminal evidence |
| Reopened artifact | Finalized, final sequence 59, fact count 59 |
| Fixture position | Historical actual 0, target 0 ticks |
| Capability requests | 1; no retries reported |
| Source retention | Unknown; not stored in this format |

Status payload begins `[00 00 00 00 04 83 64 00]`; later counters change even
though actual/target stay zero. A flat position chart must still retain observed
samples. The position is the ECU's simulated plant, not measured shaft motion.

Header SHA-256: `bab63ef1fe2c4c1a71c8306a4ce5a94ec50d3a060faae9d93ae1a7dc002336f6`.
Manifest SHA-256: `7ee2ee7b7b4a89de1c6f4acc045c350853125711d52db2cc489bd888fce8cd14`.

## Small committed fixture and software acceptance

[The hex fixture](esp-stream-2026-10-08-prefix.hex) contains the exact header
and first eight original chunk files, in order: one capability, six status
observations and one heartbeat. Hex is only a reviewable byte representation,
not a new recording format. The full-run manifest is deliberately omitted:
this extracted prefix must reopen as unclean rather than claim finalization.
Gateway/host timestamps, counters, scope and checksums are unchanged.

```sh
cargo test --locked -p cansim-application --test real_esp_recording_contract
```

The two offline tests materialize the original bytes in isolated temporary
directories. They assert source provenance, count/form, raw links, independent
clocks, repeated unchanged samples, paging and absence of continuity-valid
latest status for the extracted prefix. A second test flips the last chunk's
checksum in a temporary copy and verifies only seven chunks survive. That is
an intentionally derived storage-corruption scenario, NOT a defect observed
on hardware. No new CAN defect was found on this run. Future unexpected HIL
observations must retain their own artifact and receive a lowest-layer
reproducer where feasible; do not relabel simulated damage as physical evidence.

Both acceptance tests passed after adding the captured fixture. An independent
byte comparison against the local source confirmed all nine stored entries
exactly match the captured files. Formatting, focused test lint with warnings
denied, whitespace and documentation-link checks passed (107 Markdown files).
Production code and firmware were unchanged; no full backend suite or extra
adversarial review was needed for this test/evidence-only checkpoint.

## Native UI and limits

The current native binary was built and started against the already running
local frontend. UI automation reported the Mac locked and requested manual
unlock, so no native interaction or screenshot was obtained at this checkpoint.
The app starts in the virtual workspace; no native hardware session was opened.

This proves short passive real-CAN capture/store/reopen and offline fixture
acceptance. It does not prove native live rendering, transmission, full bus
capture, high-rate recording, Windows/Linux operation, servo movement or CAN FD
hardware. Screenshot/live chart verification requires an unlocked Mac and a
separate receive-only UI walkthrough; do not Arm merely to make a chart move.
