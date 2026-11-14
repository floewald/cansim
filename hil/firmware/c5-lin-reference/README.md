# ESP32-C5 LIN reference — inactive software checkpoint

This prepares two C5 boards with MIKROE-3816 LIN Clicks. Default role images
run a local codec self-check and leave LIN unconfigured. An opt-in, finite
receive-only monitor is available with explicitly selected RX pin and baud.
Neither profile implements a wire commander or responder or drives TX or Click
enable. No physical exchange, electrical behavior, timing, pin mapping, UART
event ordering or board readiness has been tested. Flashing and debugger
inspection each require a separately authorized procedure.

The C logic validates this one four-byte unconditional fixture: signal ID
`10`, protected ID `50`, payload `4a 55 93 e5`, enhanced checksum `96` (hex).
The host test runs positive, invalid parity, invalid checksum, other valid PID,
missing and incomplete response cases and compares computed C bytes with
`LinUnconditionalBehavior::bundled_demo()` from the actual Rust crate. A
missing response is a supplied empty observation, not a measured timeout; the
code does not identify headers, synchronize to a break, implement a schedule,
or test full LIN conformance. The Rust schedule is logical, not wire timing.

```sh
python3 hil/firmware/c5-lin-reference/tests/test_reference.py
```

For these prepared Mac worktrees, build both inactive images with the same
pinned ESP-IDF and installed tools as the sibling FD reference:

```sh
export IDF_PATH="$(cd ../cansim/hil/.toolchains/esp-idf-v5.5.5 && pwd)"
export IDF_PYTHON_ENV_PATH="$(cd ../cansim/hil/.toolchains/espressif/python_env/idf5.5_py3.12_env && pwd)"
export IDF_TOOLS_PATH="$PWD/target/c5-fd-reference/toolchain"
python3 hil/firmware/c5-lin-reference/tools/build.py commander
python3 hil/firmware/c5-lin-reference/tools/build.py responder
```

Build an opt-in receiver only after selecting a verified RX GPIO and baud:

```sh
python3 hil/firmware/c5-lin-reference/tools/build.py commander --rx-gpio VERIFIED_GPIO --baud VERIFIED_BAUD
```

Replace both placeholders with decimal values; this is a build command only.
The monitor captures for one second after the UART driver starts, then deletes
the driver. It assigns only UART1 RX; TX, RTS and CTS are `UART_PIN_NO_CHANGE`.
No transceiver enable or TX line is driven by this application. The externally
configured transceiver and an independent traffic source are necessary. RX
configuration can change the selected GPIO input routing; restoration and any
pull configuration must be verified on the real board. The image starts its
receive window on boot, without a console or remote trigger.

The helper checks SDK revision and clean submodules, compiler identity,
configuration and image metadata; it rejects UART/GPIO driver symbols in the
inactive images and `uart_write_bytes` in the monitor. The SDK itself prints
flashing suggestions during builds; they are not authorization to flash.
Build artifacts are ignored.

### Capture and extraction

`c5_lin_capture` is retained in RAM. After a separately approved deployment,
capture, and debugger attachment, inspect that symbol with the matching ELF and
save the complete debugger output and exact image identity. `phase=4` means
driver deletion returned success; phases 1, 2, 3 and 5 mean setup, capture,
cleanup and failed cleanup respectively. `error` and `cleanup_error` are ESP
error values. The 64 records preserve event type, driver-reported size, up to
32 raw data bytes and retained length. `dropped_events`, `discarded_bytes`
and `short_reads` identify local loss, but **event queue overflow, FIFO loss
without a reported event, and bytes lost before the window are unknown**.
Retain all raw records and counters before interpretation. Event types are the
numeric `uart_event_type_t` values in the pinned SDK header; do not guess them.
No timestamps, break duration or inter-byte gaps are available.

For a reproducible offline interpretation, transcribe the saved record into
JSON with `phase`, `stored`, `error`, `cleanup_error`, `dropped_events`,
`discarded_bytes`, `short_reads`, and an `events` array in order. Map the SDK
`UART_BREAK` to `{"type":"break"}`, `UART_DATA` to
`{"type":"data","reported":7,"retained":7,"bytes":[85,80,74,85,147,229,150]}`
(using actual reported size and retained bytes), and every other event to a
separate `{"type":"error"}`. Preserve the original debugger output alongside
this manual transcription. Run `python3 hil/firmware/c5-lin-reference/tools/decode.py capture.json`.
It checks the stored count and the reported and retained byte counts before decoding. It refuses reported loss, preserves each candidate's original bytes, and
reports incomplete, interrupted, bad parity, wrong ID, bad checksum or
`accepted_candidate`. This label means only that a break event followed by
seven observed bytes matched the profile; UART buffering/event ordering may not
faithfully associate those bytes, and the decoder cannot prove a LIN break,
gap, physical frame, complete capture or responder identity. Compare against
an independent trace before any physical claim. No automated debugger,
serial open or deployment command is supplied.

The host checks include `python3 hil/firmware/c5-lin-reference/tests/test_decode.py`
and a fake-driver monitor check:

```sh
cc -std=c11 -Wall -Wextra -Werror -pedantic -I hil/firmware/c5-lin-reference/tests/fake hil/firmware/c5-lin-reference/tests/test_monitor.c -o /tmp/c5-lin-monitor-test
/tmp/c5-lin-monitor-test
```

## Gate to a usable physical bench

The [Click documentation](https://www.mikroe.com/lin-click) and its
[schematic](https://download.mikroe.com/documents/add-on-boards/click/lin_click/lin-click-schematic-v100.pdf)
identify the transceiver and RX/TX and control signals; they do not establish
this actual carrier's wiring, power, electrical safe states or ESP pin mapping.
[ESP-IDF UART documentation](https://docs.espressif.com/projects/esp-idf/en/v5.5/esp32c5/api-reference/peripherals/uart.html)
describes break/error events, but this does not prove a reliable LIN header
capture or event ordering on this board. No pin or baud rate is assumed here.

To proceed, inspect the actual C5 carrier and Click revisions, transceiver
supply and voltage levels, enable/wake behavior, LIN pull-up/termination and
isolated shared-ground topology; record verified RX/TX/control mappings and
serial ownership. Review the receive-only image and extraction procedure, then separately
approve capture against a known external traffic source. A two-board exchange
additionally needs a verified break/sync/header and response implementation,
explicit fresh target/role selection, arm and finite transmission window,
runtime proof and durable audit, fault/timeout handling, and a separately
approved HIL procedure. Existing CAN FD roles or tests do not establish these.

AI/API impact: **no product capability change**. This is a local, host-runnable
firmware checkpoint without an application or AI operation; product-integrated physical LIN capture/control and their shared permission,
audit, and bounded evidence APIs remain unimplemented. No action here grants hardware authority.

## Acceptance and receipt

Scope: bounded C validation, Rust fixture comparison, two independently
cross-built inactive images; no GPIO or wire operation. The negative cases
above are the focused gate. Review risk: accidentally treating the local
self-check or a build as evidence of real wire timing or authority; stop at the
physical-bench gate above. See the parent C5 FD plan and HIL safety contract.

2026-11-05 software receipts: host C/Rust fixture and offline decoder pass;
the fake UART monitor test passes. ESP-IDF v5.5.5 pinned revision
`b774170ff46c393eeb5e495ea37936038d3f4f4f`, compiler
`esp-14.2.0_20260121`: commander inactive 144080 bytes SHA-256
`654cd34f670ae5a0a0d9b78ad020d0af294fdbec270e1569e50bb9c3f4970a29`;
responder inactive 144080 bytes SHA-256
`4cb08924d1afdcc0850cbb5d63263706c77da4b3bf268e2b3905183068ce2d61`;
monitor test build using **illustrative, unverified** RX GPIO 1 and 19200 baud,
174512 bytes SHA-256
`62babf9120e9aa0dee55e6ccee3bc55233171182309a2e28621ae6e692088ce9`.
These are compilation checks only; the example pin and baud do not authorize
or describe a real bench. No hardware was accessed.

## Active exchange feasibility checkpoint

The pinned SDK's public `uart_write_bytes_with_break` requires a nonzero data
length and sends that data **before** its break. The implementation in
`components/esp_driver_uart/src/uart.c` rejects zero length and the underlying
TX path uses `portMAX_DELAY` for its FIFO and break semaphores. Thus this API
alone does not provide the requested first standalone LIN break with a bounded
completion wait. Prepending a dummy byte would put unintended traffic on the
bus and is not this profile. The receive ISR can enqueue FIFO data and break
or error events separately, and can lose an event when its queue is full;
the current monitor cannot establish a fresh complete header for safely
automating a response. These are constraints of the chosen APIs and current
implementation, not a claim that C5 LIN is impossible.

One possible next engineering approach is to evaluate a single RMT waveform
for break, delimiter, sync and PID and an independently designed bounded RX
capture/decoder for responder triggering. The [ESP-IDF v5.5 C5 RMT
reference](https://docs.espressif.com/projects/esp-idf/en/v5.5/esp32c5/api-reference/peripherals/rmt.html)
documents symbol-based transmission and a configured end-of-transmission level;
it does not by itself establish correct LIN timing, electrical behavior, loss
handling or safe TX pin ownership. First prove symbol encoding, deadlines,
underflow handling and disarm/fault behavior in fake-driver tests and a pinned
cross-build; then require independently captured physical evidence under a
separately authorized procedure. The responder must prove a fresh break, sync,
valid PID and deadline before a one-shot reply, and must reject ambiguity,
loss or expiry. No automatic response should be based on this UART monitor's
candidate decoder.

The adjacent FD work currently has a host-only one-use policy and a fake-peer
coordinator with preauthorization audit; it has no implemented shared device
transport. Reuse its intended identity, one-use, finite-window and durable
preauthorization concepts only after a common authenticated device/session and
failure contract is implemented and tested. No such active command, arming or
physical exchange is delivered in this checkpoint.

## Independent sampled RXD analysis (offline)

`tools/analyze_samples.py` reads an existing **sample-per-row CSV**, not `.sr`
and not PulseView's edge-only or timestamp-only exports. Supply a lossless
conversion/export with a header named `sample` and a named logic channel, for
example `sample,rxd` followed by `0,1`, `1,1`, `2,0`, and so on. Sample indices
must start at zero and increase by exactly one; channel values are `0`/`1`.
Additional columns are ignored. Preserve the original capture and document the
export and selected RXD channel separately. The reader does not verify the
conversion, acquisition rate, voltage thresholds or pin identity.

For example, with a capture actually sampled at 2 MHz on `rxd` and the bus
actually configured at 19200 bit/s:

```sh
python3 hil/firmware/c5-lin-reference/tools/analyze_samples.py capture.csv --channel rxd --sample-rate 2000000 --baud 19200
```

A short contiguous segment may be exported or converted to the specified CSV;
include the idle before break and at least one idle bit after the response.
Renumber its samples from zero and pass `--sample-offset ORIGINAL_FIRST_INDEX`
to retain positions relative to the original acquisition. Record the selection
and conversion alongside the original trace. The analyzer does not extract `.sr`
files or establish conversion accuracy.

At least eight samples per bit are required; noninteger ratios such as
2,000,000/19,200 are supported without floating-point timing. Input is limited
to five million samples and 128 MB. JSON reports the SHA-256 of the analyzed
CSV, selected channel, rate, baud, supplied capture offset, break and delimiter
start, exclusive end and length in samples, and each byte's observed start,
nominal exclusive end and value. It also gives capture-relative positions.
The byte end is calculated from the selected baud, not an observed edge.
Measured break and delimiter durations have one-sample edge quantization; their
acceptance bounds conservatively account for that uncertainty. Sample lengths
divided by the sample rate are sampled durations, not analog pulse widths.

A successful result requires a captured idle, at least 13 bit times low, a
1–4 bit delimiter, sync `55`, valid PID `50`, four bytes `4a 55 93 e5`,
enhanced checksum `96`, valid UART stop bits and a final idle bit. A break or
delimiter too close to a boundary to prove the bound is rejected. Additional
traffic, unknown frame length, missing or incomplete response, malformed input,
and invalid parity/checksum produce a nonzero status and reason. For each byte,
the analyzer derives bit positions using rational arithmetic from the observed
start edge. The central quarter of each nominal bit must be stable; the guard
band between adjacent interiors may contain exactly one transition if the
values differ and none if they match. The next start must fall within two
samples of or after the nominal end and no later than four bit times afterward.
These explicit bounds can reject valid waveforms with excessive clock mismatch,
edge jitter or glitches. Conversely, this digital analysis cannot prove exact
edge timing inside a guard band, voltage levels, sender identity, propagation,
a complete bus history, safety state or successful actuation. A pass is
evidence only for the captured digital sample window, not proof of a complete
physical exchange; retain the independent original trace and bench/run record.

`python3 hil/firmware/c5-lin-reference/tests/test_samples.py` checks synthetic
valid and corrupted sampled captures, including noninteger 2 MHz / 19200 baud,
a short break, missing response, truncation, an ambiguous bit and the actual
CSV CLI. It uses no hardware.
