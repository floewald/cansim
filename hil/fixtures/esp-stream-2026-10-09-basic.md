# Independent basic checks — 2026-10-09

## Scope and acceptance

The user authorized independent basic testing while unavailable for the native
walkthrough. Tested revision `a88d7de` on `codex/live-receive-chart`, clean before
capture. Production code and firmware were not changed for these checks.

| Claim | Evidence | Not established |
| --- | --- | --- |
| The selected gateway receives real ECU CAN traffic and can save/reopen it. | One bounded five-second receive-only CLI capture, then offline inspection. | Fault-free intake, complete bus capture, native live rendering or TX. |
| Startup concerns survive later valid reception. | Original recorded prefix and offline regression with eight faults followed by capability/status. | Why the serial parser rejected the original bytes. |
| The browser chart and navigation work without hardware access. | Real browser preview: marker/raw selection, legend toggle and Operate refusal. | Native ESP chart or actuator movement. |
| Receive polling and command guards remain intact. | Focused H1/H2, physical-chart and desktop-bridge component regressions. | Real guarded Arm/target/Disarm acceptance. |

## Real receive-only run

Both `/dev/cu.usbserial-0001` and `/dev/cu.usbserial-6` were present. No holder
was reported for their `cu`/`tty` aliases. Roles remain the user's confirmed
gateway/ECU assignment, not an inference from duplicate USB descriptor serials.
Only the gateway port was opened; the ECU USB port was not opened. There was
no flash, Arm, target, Disarm or CAN transmit command. The host issued two
receive-side capability requests, including one bounded retry.

```sh
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 \
  --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 \
  --duration-ms 5000 \
  --record target/cansim/esp-stream-2026-10-09-basic-01 \
  --recording-id 10901

cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 \
  --input target/cansim/esp-stream-2026-10-09-basic-01 --limit 8
```

Both commands exited successfully. Capture closed serial before finalization;
inspection is offline and opens no device. The full recording stays ignored.

| Observation | Result |
| --- | --- |
| Source | Adapter 1, channel 0, boot 3776699135, configuration 1 |
| Profile | Classic CAN, 500000 bit/s; CAN FD unsupported |
| Retained/finalized facts | 62: one capability, 53 Classic data frames, eight host protocol faults |
| CAN IDs | Standard `0x101` motor status and `0x102` heartbeat |
| TX accepted / terminal | 0 / 0 |
| Historical fixture position | Actual 0, target 0 ticks; simulated plant, not shaft measurement |
| Source retention | Unknown; not stored in this format |

The first eight facts are host-only `CorruptPacket` concerns with no known
gateway scope. Their host timestamps are 6875, 26911, 126974, 226993, 236959,
327027, 427027 and 526933 microseconds. Capability arrives at raw fact #9,
gateway sequence 885653; the first status is raw #10 at device timestamp
83671451188 microseconds and host receipt 629992 microseconds. Its payload
is `[00 00 00 00 04 7e 64 00]`.

This recurrence belongs to the existing H3b reopen investigation. Successful
reception after a retry does not establish a fix or identify USB, power,
framing or firmware as the cause. No further hardware retries were performed
to obtain a cleaner-looking result. Raw serial-byte capture at the affected
boundary is still needed for a cause-level reproducer.

`CorruptPacket` is currently a coarse host diagnostic: the implementation uses
it for packet decoding failures and protocol-state validation failures, including
events before a known capability/scope or non-advancing sequences. These facts
therefore do not prove eight damaged serial byte packets, CAN CRC/stuffing errors
or faulty termination. Preserve more specific rejection reasons and raw ingress
at the affected boundary before selecting a repair.

Header SHA-256: `e805701256869363d3fb5fec50ffc34e14251910da7767acf6e38f8573862804`.
Manifest SHA-256: `8299710e80d3e0ac388a92d9a2c39b36fb354931ffd4ef57a786358660e5b39a`.

## Committed regression evidence

[The original byte prefix](esp-stream-2026-10-09-prefix.hex) contains the
header and first eleven chunks: eight faults, one capability and two unchanged
position observations. All twelve entries were compared byte-for-byte with
the local capture. The full manifest is deliberately omitted: the extracted
prefix must not claim finalization or continuity-valid latest status.

```sh
cargo test --locked -p cansim-application --test real_esp_recording_contract
```

All three tests passed. The new test checks concern identity/raw links,
host-only clock/scope, later capability, unchanged position samples, original
device/host timestamps, no TX facts and no latest status for the extracted
prefix. It tests the recording/analysis behavior, not the cause of serial
corruption; this fixture contains persisted typed facts, not raw serial input.
The existing deliberately damaged offline copy remains a separate synthetic
storage-corruption test.

## Browser and software checks

Used the already-running local frontend at `http://127.0.0.1:1420/?preview=1`
in an isolated Playwright session. Its data is cached completed Rust virtual
sessions, not today's real recording or a running simulation. Verified:

- The chart, grid, received markers and right-side legend render.
- Selecting the 100 ms position marker highlights raw frame #7.
- Hiding/restoring SpeedPercent removes/restores its chart lane.
- Loading the next virtual trace page grows the visible evidence from four
  to eight frames and extends the chart to 700 ms.
- Operate shows the hardware-unavailable message, not physical controls.

The inspected desktop-sized screenshot is saved locally as
`output/playwright/cansim-basic-2026-10-09.png` (ignored). The browser console
reported a missing `favicon.ico` (404); no application runtime error was
observed in these checks. This cosmetic issue was not repaired in this slice.

Focused H1, H2, physical-chart and desktop-bridge tests passed, as did the
real-recording acceptance tests, formatting, focused lint with warnings denied,
the documentation gate (110 Markdown files) and whitespace checks. No full
workspace suite or extra architecture review was needed for this evidence-only
checkpoint. Native UI interaction, physical TX/recovery and servo verification
remain open; the browser screenshot must not be presented as live HIL proof.
