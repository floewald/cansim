# Bounded fault-bench HIL evidence — 2026-10-09

## Scope, source and safety

Source `cb677cb42883133fcad25b734a8b166c334a67a7`, branch
`codex/hil-fault-bench`; pinned ESP-IDF
`b774170ff46c393eeb5e495ea37936038d3f4f4f`. The user confirmed the ESPs
remained connected and the servo was not attached. Gateway and ECU roles
remain the user's `/dev/cu.usbserial-0001` and `/dev/cu.usbserial-6`
assignments, not an inference from USB descriptor serials. Both ports were
present, with no reported serial owner before the run.

The owned isolated two-ESP fixture uses Classic CAN at 500000 bit/s,
GPIO21/22 and previously verified common ground/termination. No actuator,
vehicle or company bus was connected. Fault profiles exclude H2 commands and
servo output. The host never armed or sent CAN commands; capability-only
queries and ECU periodic status/heartbeat are distinct from control traffic.
This run flashed/reset the gateway fault image, restored normal gateway
firmware, flashed/reset the ECU fault image, then restored normal ECU firmware.
Every flash completed with all programmed image hashes verified. No eFuses,
debugger security, wiring or power settings were changed.

## Captures and acceptance

All captures exited successfully and finalized; all had one capability query,
one capability report, zero TX-accepted/terminal facts, and no omitted
diagnostic concerns. Originals stay under ignored `target/cansim/`.

| Recording / suffix after `fault-bench-2026-10-09-` | Duration | Facts / CAN | Observed concerns | Verdict |
| --- | --- | --- | --- | --- |
| 31100 / `baseline-01` | 5 s | 61 / 58 | Two `EventBeforeCapabilities` before capability #3. | Known startup-ordering classification retained; no post-capability gap. Not a fault-free baseline. |
| 31101 / `gateway-01` | 5 s | 62 / 59 | One framing rejection #5 and one exact event-position gap #6. | Selected serial-damage/recovery acceptance passed. |
| 31102 / `gateway-refresh-01` | 1 s | 13 / 11 | One framing rejection #1 before capability #2. | No post-capability injected fault/gap in this bounded reconnect; startup framing cause remains unknown. |
| 31103 / `normal-gateway-01` | 2 s | 25 / 24 | None. | Restored normal gateway baseline passed before ECU injection. |
| 31104 / `ecu-01` | 15 s | 161 / 159 | One `EventBeforeCapabilities` #1 before capability #2. | Selected status-pause/heartbeat/recovery acceptance passed; startup concern retained separately. |
| 31105 / `restored-01` | 5 s | 61 / 60 | None. | Both normal images restored; final passive baseline passed. |

### Gateway framing fault

Gateway boot 4264472569, configuration 1. Capability is raw #1, gateway
sequence 0. Raw #2–4 are valid observations with sequences 1–3. Raw #5 is
host `PacketFramingInvalid` at host receipt 328912 µs, with the last known
scope but no fabricated gateway timestamp. Raw #6 is host
`GatewaySequenceGap Exact(1)` at 337930 µs. Raw #7 is the valid successor,
gateway sequence 5, device timestamp 10745104 µs, host receipt 337930 µs.
Raw #8 is status sequence 6, followed by valid reception through the capture.
This matches the deliberate fourth-observation serial mutation. The gap
counts one gateway event position, not proof of a missing CAN transmission.

Reopening retained the same boot, capability sequence 391 and contiguous
CAN sequences 392–402. The one startup framing rejection had no known scope
and occurred at 3498 µs, before capability at 9867 µs. It must not be hidden
or declared a second injection. Starting acquisition inside a packet is a
plausible hypothesis, **not an established cause**: raw rejected bytes/read
boundaries were not stored. No exact mid-packet-acquisition regression exists
yet. Existing malformed-prefix recovery and startup-reason tests cover the
diagnostic behavior, not that physical cause. H3b remains open.

### ECU status pause

The restored gateway retained boot 101900635, configuration 1. The recording
contains 129 status frames (`0x101`) and 30 heartbeats (`0x102`). All accepted
CAN sequence positions are contiguous after capability sequence 470.

| Evidence | Value |
| --- | --- |
| Last pre-pause status | Raw #94; gateway timestamp 173639091 µs; status counter 98 |
| First resumed status | Raw #99; gateway timestamp 175739095 µs; status counter 119 |
| Timestamp gap | 2100004 µs; expected approximately 2.1 s between adjacent published statuses |
| Counter delta modulo 256 | 21; consistent with 20 suppressed scheduled status intents |
| Heartbeats inside status gap | Raw #95, #96, #97, #98 |
| Gateway sequence gaps | Zero |

The nominal two-second suppression window produces a roughly 2.1-second
gap between the last pre-window and first post-window 100-ms statuses.
These are gateway software-receive timestamps, not wire timestamps or
measured shaft feedback. Actual and target remained zero throughout this
receive-only test. A read-only extraction of the full 161-fact inspection
asserted delta 21, four heartbeats, no accepted-sequence gaps and timing
within 10 ms of 2100000 µs. This was a one-off HIL check, not a new test
framework or automatic freshness alarm.

## Commands and identity

Each role was selected in the ignored local configuration before its build
and flash. GPIOs and servo-disabled settings were preserved; the original
gateway local configuration was restored after the run. Commands followed
the [fault-bench procedure](../docs/fault-bench-verification.md), with
`fault-build`/`fault-flash` for the experiments and
`physical-build`/`physical-flash` for restoration.

Each receive command used this shape with the table's duration, path and ID:

```sh
cargo run --quiet --locked -p cansim-cli -- receive gateway-h1 \
  --port /dev/cu.usbserial-0001 --adapter 1 --channel 0 \
  --duration-ms 15000 \
  --record target/cansim/fault-bench-2026-10-09-ecu-01 --recording-id 31104
cargo run --quiet --locked -p cansim-cli -- inspect physical-stream-v1 \
  --input target/cansim/fault-bench-2026-10-09-ecu-01 --limit 256
```

All complete recordings contain fewer than 256 facts; full offline inspection
of gateway and ECU experiments reported `has more: false`. Build manifests
retain every bootloader/partition/application identity. Application SHA-256:

| Role/profile | SHA-256 |
| --- | --- |
| Gateway fault | `2163b70de18f4ed3a05ac4d40d4691bc0358112f9fdf15ba7950dd9073092a2f` |
| Gateway normal, restored | `b51ddb495df31ecc559c24f9072304f686d945c5c50ead36142e18a9576a7980` |
| ECU fault | `e2a8cc125290846fbcd5a023c741d64cc02757a17f07001ed20a942ad13b62b4` |
| ECU normal, restored | `d375127ac19673b568b14711008a5fc8ec398ef708fddee21400136c39644657` |

Recording header/manifest SHA-256:

- 31101 header: `0b1833c81b939b66efdfa1404110f6d29e93fc7b7a8b9c57c2b8d6f0140cea54`;
  manifest: `dd2821112ecd8a330b9facc3ab89ab06c621d546c76226bc03c9f9fb7b72b5ad`.
- 31104 header: `801a3058ae8fa8854860f843ea1dff471b62cd428c17824ff571fa581b62c899`;
  manifest: `44d9563cac61df04d49ff8bd4e9cf489e2f02f9c5348b943f43e3acd1cc6c3be`.

## Committed regression and return point

[Original gateway prefix](fault-gateway-2026-10-09-prefix.hex) retains the
header and first eight chunks byte-for-byte. It deliberately omits the
finalization manifest; an extracted prefix cannot claim latest status.
The application regression checks exact concern kinds/raw links, host-only
metadata, unchanged recovery clocks/sequences, chart segmentation and no
latest value for an unfinalized prefix. It failed before the fixture existed,
then all four real-recording contract tests passed. All nine fixture entries
were independently compared with the original bytes. Run:

```sh
cargo test --locked -p cansim-application --test real_esp_recording_contract
```

This proves recording/analysis retention, not reproduction of rejected serial
ingress or physical delivery. No native UI, H2 control-fault recovery,
electrical-error injection, CAN FD, load, indefinite recording, complete-bus
capture, servo movement or automatic stale alarm is claimed. Firmware/build
and full audit identity are not embedded in the recording container; this
run record supplies external context. H3b startup ingress/root cause and H2
mixed-error read-batch evidence loss remain open.

Return to R2/M2/H2d recording controls/health, then R2L/M2a long-running
recording. Main integration remains pending the user's separate approval.
