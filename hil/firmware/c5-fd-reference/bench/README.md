# Isolated C5 CAN FD first exchange

This opt-in bench profile is a synthetic 12-byte request/reply, not the Cansim
Run gateway. Ordinary reference builds remain CAN-inactive rehearsals. There
are no actuator commands, periodic transmissions, retries, bus recovery or
automatic rearm. Use only an explicitly authorized isolated two-board bench.

## Verified mapping

Waveshare ESP32-C5-WIFI6-KIT-N32R8, MIKROE-5888 CAN FD 7 Click, VIO 3.3 V.
Each board supplies only its own Click; common ground, STB grounded, one TERM
jumper per end. The user measured 59.8 ohms across CANH/CANL without power.
GPIO4 is controller TX -> Click main header **RX** (chip TXD); GPIO5 is controller
RX <- Click main header **TX** (chip RXD). Do not reverse these confusing
Click header names. UART bridge TX/RX uses GPIO11/GPIO12, 115200 8N1.

| Role | UART bridge serial | Observed base MAC |
| --- | --- | --- |
| Gateway | 5B90037250 | 10:bd:a3:df:5d:58 |
| ECU | 5B90037242 | 10:bd:a3:df:5c:f8 |

The Mac port names observed were `/dev/cu.usbmodem5B900372501` and
`/dev/cu.usbmodem5B900372421`. Verify current role/port and ownership every
physical procedure; names in this document are not permission.

Analyser D0 red -> gateway GPIO4; D1 brown -> gateway GPIO5; D2 yellow ->
ECU GPIO4; D3 orange -> ECU GPIO5; D4 blue -> gateway RST; D5 green -> ECU RST.
White ground -> common ground. Grey/purple/black CLK remain unconnected.

## Build and run

Use the pinned SDK/compiler environment in the parent guide, then:

```sh
python3 hil/firmware/c5-fd-reference/tools/build.py gateway --bench
python3 hil/firmware/c5-fd-reference/tools/build.py ecu --bench
```

Outputs are `target/c5-fd-reference/{gateway,ecu}_bench/`, separate from
inactive and passive profiles. Preserve the generated flash argument JSON,
images, ELF and source hashes before an authorized flash. Flasher chip check
must be ESP32-C5; no whole-chip erase or eFuse changes are required.

After flash, this explicit command authorizes one fixed synthetic exchange:

```sh
python3 hil/firmware/c5-fd-reference/bench/run.py \
  --gateway /dev/cu.usbmodem5B900372501 \
  --ecu /dev/cu.usbmodem5B900372421 \
  --gateway-elf target/c5-fd-reference/gateway_bench/c5_fd_gateway_bench.elf \
  --ecu-elf target/c5-fd-reference/ecu_bench/c5_fd_ecu_bench.elf \
  --audit /absolute/new-run/exchange-audit.jsonl \
  --authorize-isolated-exchange
```

Python 3.11+ and `pyserial` are required. The CLI makes no reset requests; opening these bridges
nevertheless produced boot messages on the measured Mac. It retains a fixed
750 ms startup intake before the sole ID query, without command retries.
Identity/role/ELF/pins/timing/inactive state are checked before authorization.
The create-new audit is fully written and synced before either PREP. ECU is
prepared before gateway, then GO admits one request. Success requires both
controller completions and correlated application results, not just queue
admission. Output is JSON; raw UART and terminal/cleanup facts remain in the
audit. Both terminal and transcript audit must succeed before CLI success.

Device authorization expires five seconds after PREP receipt. Startup and
exchange polling deadlines are bounded checks, with up to one transport call
of overshoot (write up to 200 ms, read up to 500 ms). UART supervision outranks
the controller worker. IRQ and idle-task watchdogs remain enabled with panic
reboot; reboot initializes CAN inactive. The unmodified SDK can wait inside
controller startup or with interrupts disabled: host timeout cannot cancel it.
STB grounded permits protocol ACK/error signaling once enabled. Expiry/revoke
cannot retract an in-flight frame, and disable success does not independently
prove quiescence. On fault/timeout stop, preserve evidence, power off before a
new physical attempt. Never retry/reset until a pass. This profile does not
meet production hard-quiescence requirements.

## Saved-capture analysis

Keep captures short: the first test used **24 MHz, 240 M samples (10 seconds)**.
The six channels occupied one byte/sample, but the quiet `.sr` compressed to
239642 bytes. Confirm acquisition from real sample receipts before exchange.

Decode offline using the installed sigrok CLI and retain its stderr/status:

```sh
sigrok-cli --dont-scan -i /absolute/new-run/exchange.sr \
  -P 'can:can_rx=Gateway RX:nominal_bitrate=500000:fast_bitrate=2000000' \
  --protocol-decoder-samplenum --protocol-decoder-ann-class \
  > /absolute/new-run/can-decoded-samples.txt
python3 hil/firmware/c5-fd-reference/bench/verify_capture.py \
  --capture /absolute/new-run/exchange.sr \
  --annotations /absolute/new-run/can-decoded-samples.txt \
  --audit /absolute/new-run/exchange-audit.jsonl
```

The verifier checks exact IDs, standard FD+BRS, DLC9, all payload bytes, ACK,
frame completeness/order and annotation sample extents against the scoped
sequence/value and 10-second archive. It returns input hashes and sample
ranges. Input hashes identify the supplied files; the operator must preserve
the decoder invocation tying annotations to that capture. It does **not**
independently validate CRC, analogue signal quality or long-term reliability.
No decoder output is substituted for original samples. Physical files remain
local under the trace corpus policy.

## Offline checks

`tests/test_run.py` covers identity, durable authorization, partial/failed
writes, timeout, lost UART, terminal/transcript failures and startup intake.
`tests/test_capture.py` uses generated annotations including wrong payload,
flags, ACK, duplicate/missing frames and truncated extents. `protocol_test.c`
checks the bounded command parser. `test_firmware.py --sdk <pinned SDK root>`
executes the actual worker with SDK types and fake hardware, in both roles,
including expiry during enable and failed transmit/shutdown. These tests do
not establish real scheduling or watchdog behavior.

## First physical result — 2026-11-14

Both ESP32-C5 revision 1.2 boards flashed with verified writes. The first
immediate ID query timed out; passive UART showed ROM startup after opening.
After implementing the fixed startup intake, both role/ELF identities matched.
No CAN had been enabled before that correction.

One audited exchange then passed at 500 kbit/s arbitration / 2 Mbit/s data:
request `0x510` payload `0101cb2511d2a50200000000`; reply `0x511` payload
`0102cb2511d2a50200000000` (sequence 3524339147, value 677). Each role reported
one admitted frame, one successful TX callback and one matched application
frame, zero reported errors/drops, followed by CLOSED/revoked and successful
disable return. Independently decoded gateway RX matched those exact frames,
FD+BRS and ACKs. Request starts at sample 91171839 of 240000000; response at
91198364. Evidence lives locally in `Cansim-evidence/c5-first-exchange-20261114`.
No reset was requested, and no rearm, second exchange or extended campaign followed this success.

Gateway app SHA-256: `70cbceb079a0a6dd751a1c6fde5cc4e5f8a09a757d90b26bb1589f8ae498147b`.
ECU app SHA-256: `7f4b16c0fa011d90299530ba45cb3c854737d5a90167f55232089142cb518737`.
Raw `.sr` SHA-256: `0866f37c396ea12ee0220e8d98207d931fd91a935f1e6d5b6f63dcd2b7527f0c`.
This is first-exchange acceptance only; the old Classic CAN intermittent fault
remains unresolved. Next product slice is a C5 transport/session provider with
virtual tests and shared UI/API ownership, not further demo-only controls.
