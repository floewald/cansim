# From bits and ESP pins to Cansim's architecture

Start here if you want to understand the implementation rather than only use
the demo. Follow one value through the wires, firmware and laptop code. You do
not need to read the entire repository first.

This is a learning guide, checked against the source on 2026-10-16. The guarded
gateway explanation and measurement lesson were checked/updated on 2026-10-18.
It is maintained manually alongside relevant code changes, not automatically
generated or a guarantee that every example always matches the newest profile.
It explains
existing contracts, not a new architecture decision, wiring verification or
permission to operate hardware. Examples below do not send anything.
For feature readiness use [current work](../plans/current-work.md); for a
project-status explanation use [the demo map](current-demo-map.md).

## 1. The mental model: three different conversations

```text
Laptop / Cansim
    ↕ USB connection to the board's USB–UART bridge
Gateway ESP: UART peripheral ↔ gateway firmware ↔ CAN controller
                                                    ↕ TX/RX logic pins
                                              CAN transceiver
                                                    ↕ CANH / CANL
                                              CAN transceiver
                                                    ↕ TX/RX logic pins
ECU ESP:                                      CAN controller
                                                    ↕
                                             motor-example code
```

1. **UART** carries bytes between the gateway ESP and its USB bridge.
2. **The Cansim gateway protocol** gives those bytes packet boundaries,
   message types, checksums, session identity and meaning.
3. **CAN** carries frames between the gateway and ECU controllers. Our
   **motor protocol** defines what particular CAN IDs and payloads mean.

The laptop opens a serial device exposed by the USB bridge; it does not sample
GPIO pulses itself. The gateway translates between protocols, rather than
electrically passing UART bits onto CAN. An ordinary target ECU needs our
selected CAN messages, not the Cansim gateway's serial protocol.

## 2. A small vocabulary before the code

| Term | Meaning here |
| --- | --- |
| Bit | One binary digit, 0 or 1. |
| Byte / octet | Eight bits; values 0..255. `uint8_t` in C, `u8` in Rust. |
| Hexadecimal / hex | Compact number notation: `0xD5` means decimal 213. One hex digit represents four bits. |
| Payload | The data inside a particular message. Always ask: CAN payload or gateway-packet payload? |
| Frame | A structured transmission at a specified layer; a CAN frame is not a UART character. |
| Codec | Code that encodes values into bytes and decodes bytes into values. |
| Signal | A meaningful value extracted from a payload, such as position with a unit. |
| Bitrate | Bits per second on a link; not messages per second. |
| Baud | Symbols per second. For our ordinary binary UART, the numeric baud and bit rates coincide. |
| GPIO / peripheral | A configurable chip pin / a hardware function such as UART or the CAN controller. |
| Driver | Software configuring and operating a peripheral or external device. |
| Adapter | Cansim code translating a particular external interface into its internal contracts. |
| Firmware | The program built/flashed for an ESP, rather than the laptop program. |
| ECU | Electronic control unit; our second ESP acts as the example ECU. |

## 3. UART: one byte becomes a timed waveform

Our gateway configures **115200 baud, 8N1**: eight data bits, no parity,
one stop bit; no hardware flow control. In this arrangement idle is high,
start is low, and data is sent least-significant bit first.

For the byte `0x02`:

```text
Written binary:           00000010
Data bits in wire order:  0 1 0 0 0 0 0 0
UART character:           start 0 | those 8 bits | stop 1
```

One bit lasts `1 / 115200 ≈ 8.68 µs`. A complete character takes ten bit
periods, approximately `86.8 µs`, without extra idle time. Its eight useful
data bits therefore do not mean 115200 useful bytes per second: the ideal
8N1 ceiling is 11520 bytes/s, before our gateway-packet overhead.

In [h1_gateway_uart_espidf.c](../../hil/firmware/h1-gateway/main/h1_gateway_uart_espidf.c),
open `h1_gateway_uart_start_protocol_diagnosed` (the ordinary startup wrapper
calls this same implementation):

```c
.baud_rate = H1_GATEWAY_UART_BAUD_RATE, /* 115200 */
.data_bits = UART_DATA_8_BITS,
.parity = UART_PARITY_DISABLE,
.stop_bits = UART_STOP_BITS_1,
```

The driver configures the ESP's UART hardware. Later, `uart_write_bytes()`
hands it bytes; the peripheral produces the start/data/stop waveform. Our
motor code does not manually toggle a GPIO for each UART bit.

Both ends and the PulseView decoder need matching settings. Wrong settings can
turn correct pulses into incorrect decoded bytes. PulseView's sample rate is
different again: 2 MHz means one analyser sample every 0.5 µs, not a 2-Mbaud
UART connection. See the real screenshot and cursor exercises in the
[UART/PulseView walkthrough](uart-capture-walkthrough.md).

### Which pins?

| Function in our configured bench | ESP pin | Direction, viewed from the ESP |
| --- | --- | --- |
| UART0 TX / board TX0 | GPIO1 | ESP → USB bridge/laptop |
| UART0 RX / board RX0 | GPIO3 | USB bridge/laptop → ESP |
| TWAI TX | GPIO21 | CAN controller → transceiver CTX |
| TWAI RX | GPIO22 | Transceiver CRX → CAN controller |

UART pins are set by `uart_set_pin()` in the UART file. The CAN pin example
lives in [h1_board_config.local.h.example](../../hil/firmware/h1-common/h1_board_config.local.h.example);
the actual local header/build profile is bench-specific. These are our
configured pins, not universal CAN pins or fresh proof of today's wiring.
TX/RX names are always relative to a particular device.

This table is for understanding existing wiring, not a probe-attachment recipe.
Do not connect an ordinary logic-analyser input directly to CANH/CANL based on
it. Follow the [analyser preflight](../../hil/docs/logic-analyser-getting-started.md)
for an actual measurement.

## 4. CAN: the controller and transceiver do different jobs

The ESP32 CAN controller is named **TWAI** in Espressif's API. The controller
handles CAN framing, arbitration and protocol checks. The external transceiver
converts between its logic-level TX/RX signals and the differential CAN bus.
Neither knows that a payload represents a motor position.

In [h1_motor_twai_espidf.c](../../hil/firmware/h1-motor-ecu/main/h1_motor_twai_espidf.c),
`h1_motor_twai_start` selects `TWAI_TIMING_CONFIG_500KBITS()`: **500000 bit/s**.
One nominal CAN bit is 2 µs. This is independent of UART's 115200 setting;
the two links have different framing and overhead. A slower UART can become
a bottleneck even when a short low-rate CAN example works.

A simplified Classic-CAN data frame contains:

```text
Start → arbitration/identifier → control/DLC → data → CRC → ACK → end
```

- **Identifier:** message identity and part of arbitration priority, not
  inherently a destination ECU address. Our examples use standard 11-bit IDs.
- **DLC:** data-length code. Our Classic data-frame examples use values 0..8
  for that many payload bytes; CAN FD has a different mapping above eight.
- **CRC:** an error-detection checksum, not security authentication.
- **ACK:** CAN-level acknowledgement by another receiver; not proof that the
  intended ECU application accepted the command or moved a motor.
- **Bit stuffing:** CAN inserts certain bits to maintain synchronisation;
  a payload's bit count alone is not a complete wire-duration calculation.

UART start/stop bits do **not** surround each CAN payload byte. The ESP's CAN
controller creates the wire-level frame from the identifier/flags/length/data
we supply. Look at `h1_motor_twai_publish_fixed_output`: it fills a
`twai_message_t` and calls `twai_transmit()`.

The usual two endpoint 120-ohm terminators read about 60 ohms in parallel on
an unpowered high-speed CAN bus. This checks termination, not payload meaning,
bitrate or software readiness. See [CAN fundamentals](can-fundamentals.md)
for the resistance examples and hardware limits.

## 5. Follow a target value into the ECU

Our physical example is **motor-target-v1**, with these Classic data frames:

| Message | Standard ID | Payload length |
| --- | --- | --- |
| Motor command | `0x100` | 3 bytes |
| Motor status | `0x101` | 8 bytes |
| Heartbeat | `0x102` | 2 bytes |

These meanings are our example's contract, not part of the CAN standard. A
DBC file can describe signal layouts for other networks; the bytes cannot
reliably tell us their units or meaning on their own. Multiple ECUs can share
one bus/adapter; a CAN ID alone is not a trustworthy node inventory.

An illustrative enabled target of **725 ticks** is:

```text
Standard Classic data, ID 0x100, DLC 3
Payload: D5 02 01
```

725 decimal is `0x02D5`. We put the low byte first: **little-endian**.
Byte 2 bit 0 enables the fixture; the remaining control bits must be zero.
The ECU reconstructs the target in
[motor_ecu.c](../../hil/firmware/h1-portable-cores/src/motor_ecu.c),
`h1_motor_ecu_receive`:

```c
target = (uint16_t)frame->data[0] | ((uint16_t)frame->data[1] << 8U);
```

`<< 8` moves the high byte into bits 8..15; `|` combines the two parts.
Thus `213 + 2 × 256 = 725`. The function also checks identifier form, length,
range and reserved bits before changing ECU state.

**Byte order is not UART bit order.** Little-endian answers which byte of a
multi-byte number comes first. UART least-significant-bit-first answers which
bit of each byte travels first. Both must match their own contract.

The corresponding Rust functions `encode_motor_command` and
`decode_motor_command` in
[codec.rs](../../crates/cansim-motor-target-v1/src/codec.rs) use
`to_le_bytes()` and `u16::from_le_bytes()`. Comparing these small C/Rust
functions is a useful first code-reading exercise.

The example plant advances at most one position tick per 10-ms model step.
This is software-model behaviour, not measured servo motion. Firmware
[app_main.c](../../hil/firmware/h1-motor-ecu/main/app_main.c) connects received
frames, the portable ECU model and TWAI publication.

## 6. Follow a status frame back into a signal

One payload you previously pasted was:

```text
0x101 [00 00 00 00 04 DF 64 00]
```

| Byte offset | Value | Our fixture's interpretation |
| --- | --- | --- |
| 0..1 | `00 00` | Actual/model position 0, unsigned 16-bit little-endian |
| 2..3 | `00 00` | Stored target 0, same encoding |
| 4 | `04` | Flags: bit 2 set, at minimum; enabled/moving bits clear |
| 5 | `DF` | Rolling status counter 223; wraps after 255 |
| 6 | `64` | Fixed model rate 100 ticks/s |
| 7 | `00` | Reserved byte, required to be zero |

Find `h1_make_status` in the C file and `decode_motor_status` in the Rust codec.
They are the producer and consumer of the same byte layout. The complete
[fixture contract](../fixtures/motor-target-v1.md) is the reference.

On a healthy model sequence, status is due every 100 ms and heartbeat every
500 ms; see the interval constants in
[motor_ecu.h](../../hil/firmware/h1-portable-cores/include/h1/motor_ecu.h).
These application publication periods are not the CAN bitrate. Software
scheduling, queueing and errors can affect observed arrival times.

The older virtual **motor-v1** example uses a different CAN-FD status layout.
The same numeric ID does not make those payloads interchangeable: identifier
format, frame form, length and definition/profile must all match.

## 7. How CAN observations cross the UART link

```text
CAN controller receives a frame
  → gateway adds capture/session metadata and a device-side timestamp
  → packet fields + checksum are encoded/framed
  → UART sends many bytes
  → laptop buffers/validates complete gateway packets
  → application admits the observation for the current session
  → raw evidence feeds recording and decoded/display views
```

The gateway packet is an **envelope around a CAN observation**, not the CAN
frame's original electrical waveform. It can also carry non-CAN-frame messages,
such as discovery or capture control. UART supplies characters, not complete
application-packet boundaries. One OS read may contain half a packet or several.

Our framing uses **COBS** to encode the packet body without zero bytes, a
trailing zero as delimiter, and **CRC-32C** to detect corruption. The checksum
is separate from CAN's own CRC. See the
[v2 packet contract](../architecture/gateway-packet-v2.md) and
[Rust codec](../../crates/cansim-physical/src/gateway_packet_v2.rs).
The historical PulseView tutorial's capability packet is **v1**; do not copy its
byte positions into a v2 decoder.

For the separate receive-only RX-v2 ESP binding, read
`h1_gateway_run_session_v2_rx` in
[h1_gateway_session_v2_espidf.c](../../hil/firmware/h1-gateway/main/h1_gateway_session_v2_espidf.c).
It services UART requests, drains CAN observations and writes admitted output
through the shared runtime. Capture **Start/Ready/Stop** establish receive
boundaries; they do not grant CAN transmit permission. Understanding this
handshake is the next step after understanding individual bytes.

The guarded-v2 binding instead uses `h1_gateway_guarded_v2_start_diagnosed`
and `h1_gateway_guarded_v2_step_diagnosed` in
[h1_gateway_guarded_v2_espidf.c](../../hil/firmware/h1-gateway/main/h1_gateway_guarded_v2_espidf.c).
The explicitly selected source-fault test image deliberately enters Failed
after successful startup. A valid Discover reply saying Failed proves a
working request/reply path for that boot; it does not mean healthy capture,
CAN transmission permission or motor movement. Its separate GPIO25 marker
variant exposes bounded startup/progress pulses, not UART text. Physical CH5
is internal D4 on our analyser; marker GPIO25 is on the gateway, not the ECU.

## 8. Architecture: what does “flexible” actually require?

The [architecture overview](../architecture/overview.md) owns the full rules.
For learning, think of four responsibilities:

| Responsibility | Owns | Should not need to know |
| --- | --- | --- |
| UI / CLI | User input and presentation | GPIO assignments, UART framing or vendor handles |
| Application | Session/connection ownership, commands, permission, audit and coordination | How a particular chip drives an electrical pin |
| Domain and example codecs/models | Valid CAN values, signal meaning, deterministic model rules | React, serial device names or ESP-IDF |
| Adapters / platform bindings | OS serial, vendor SDK, local files, ESP UART/TWAI calls | Widget layout or new invented motor semantics |

UI requests flow through the application. Adapters implement contracts owned
inward; core/domain code must not import ESP or vendor APIs. This is a
dependency rule, not a claim that data only travels in one direction.

| Desired change | Expected place to change | What should remain reusable |
| --- | --- | --- |
| Move CAN TX/RX to other supported ESP pins | Verified board configuration / firmware binding | Motor payload layout and host signal decoder |
| Replace ESP gateway with a vendor CAN interface | New adapter plus capability/timestamp/loss mapping and acceptance tests | CAN values and compatible signal definitions; application/display contracts where semantics match |
| Replace motor example with another ECU | Project/definitions, codecs/model where necessary, panel bindings | Generic raw CAN capture/recording and chart components |
| Redesign or detach a chart window | Presentation/layout and its subscriptions | Sole capture owner, underlying raw evidence and recording pipeline |
| Add LIN later | LIN-specific protocol/adapter semantics | Narrow shared lifecycle, clocks and storage/audit coordination where applicable |

These are intended boundaries, not promises of zero work. Different adapters
have different capabilities and timestamp/loss guarantees. A chart cannot
upgrade a software timestamp to a hardware timestamp. LIN is not CAN with a
different name; we do not force both through a universal frame/send API.

One owner reads a physical connection and distributes evidence. Two windows
must not each open/read the serial port. A slow/closed chart must not drive
capture or become the recorder's data source. Raw bytes/events, decoded
signals and UI projections stay distinct so a decoder can be checked or changed
without rewriting the original evidence.

That is the ownership rule and migration direction, not a claim that every
older native screen already uses the latest background owner. Check current
work for the remaining v1/v2 native integration.

On this bench firmware is C with ESP-IDF bindings; the laptop engine/application
is Rust, with a Tauri/React desktop shell. Portable C cores and Rust consumers
can be tested without an ESP. An internal software **port** is an interface
contract, not a physical connector or a `/dev/cu.*` device name.

## 9. Read a little code, then predict something

Use VS Code's symbol/text search for the names above; line numbers can change.
These exercises use source or saved files only:

1. Read the UART configuration and locate all four parts of `115200/8N1`.
   In the saved PulseView recording, find a start bit and measure a bit period.
2. Predict the target bytes for 500. Answer: `F4 01`; enabled command
   `F4 01 01`. Find the C and Rust expressions that produce/reconstruct it.
3. Decode `04` into bits. Answer: `00000100`; check the at-min flag in
   `h1_make_status`. Predict how enabled and moving together become `03`.
4. Read `h1_motor_twai_publish_fixed_output`. Find where payload bytes end
   and the controller driver's responsibility begins. You will not find code
   manually adding CAN CRC/ACK bits there.
5. Ask which file should change if GPIO21 becomes another verified supported
   pin. If a chart or motor codec needs that pin number, question the boundary.

Optional hardware-free byte-contract tests, from the repository root:

```sh
cargo test --locked -p cansim-motor-target-v1 --test motor_target_contract --offline
cargo test --locked -p cansim-physical --test gateway_packet_v2_contract --offline
```

These verify selected software contracts, not the complete physical waveform.
Different clocks, missed frames, electrical margins and mechanical movement
need their own evidence. A queued command, UART write, CAN ACK, controller
result and ECU status are five different things—not five spellings of success.

Continue with the [PulseView tutorial](uart-capture-walkthrough.md) for a real
capture, [frames to signal analysis](trace-and-signal-analysis.md) for derived
views, and [simulation/HIL](simulation-and-hil.md) for what tests can prove.

## 10. A measurement is a system too

Our [October 18 observer experiment](../../hil/fixtures/gpio25-observer-2026-10-18.md)
provides a useful engineering lesson. The gateway returned its deliberately
injected Failed report, but the analyser retained only 44,452,352 of the
requested 240,000,000 samples. Its command exited successfully despite that
shortfall. File creation, process success and complete measurement are three
different acceptance claims.

At 8 MHz, 44,452,352 samples represent only 5.556544 seconds of nominal sample
time, not 30 seconds. USB waiting adds wall-clock time without necessarily
adding samples. A missing pulse outside the captured data cannot tell us
whether the firmware executed that stage. Flat digital high/low is not a
multimeter voltage reading or independent proof of probe contact.

We then removed flashing and host requests while retaining the same hub,
five channels and 8 MHz rate. One analyser-only baseline captured exactly
80,000,000 samples in 10 seconds, with no empty USB timeouts. GPIO25 was sampled
low throughout, consistent with its marker idle level. No startup pulses were
expected because no gateway reset was requested. This proves that baseline
can work, not that the earlier USB interruption or gateway silence is fixed.
The experiments also differ in requested duration and device history; a single
comparison does not establish that flashing caused the interruption.

A later coordinated ready/press/done capture covered the gateway reset and
recorded complete marker codes1..9,11 plus the ESP ROM boot banner. Code9 means
initialization completed; code11 means the first service step was reached.
Code10 is a startup-error marker, so its absence is expected on this startup
path, not a missing sequence number. No host request was sent in that test;
absence of request/reply markers therefore does not imply a receive failure.
Always ask whether an event was actually stimulated before diagnosing its absence.

The subsequent paired request/reply measurement showed codes12..15 and exact
agreement between the analyser's UART bytes and the host diagnostic bytes:
16 bytes sent,46 bytes received, one valid Failed report. Code15 alone means
local write acceptance; matching physical capture and host ingress provide the
additional evidence of delivery in that run. This still does not establish why
an older image/boot was silent, nor reproduce a loose contact in software.

Finally, the approved normal-firmware restoration passed a five-second CLI
receive run:60 CAN frames, clean Stop and453recording records independently
reopened. The deliberately Failed test image is no longer installed. This
closes the restoration/receive gate, not the historical root-cause question,
native UI integration or physical motor verification.

For a technical discussion, practise separating:

- **Observation:** the sample count is short; the log records empty transfers.
- **Hypothesis:** a shared USB path, device behavior or concurrent flashing
  may contribute. None is yet established as the cause.
- **Discriminating experiment:** isolate acquisition first, then plan a
  capture around one controlled reset without reflashing.
- **Acceptance:** verify the actual sample count, transport warnings and
  coverage of the event, not only the command exit status.

For a manager, the useful question is: "What does this evidence establish,
what remains uncertain, and what is the least costly next test?" A clean
baseline narrows the investigation; it does not close every fault report.
