# Reading our first paired UART capture

This learning walkthrough uses the operator's PulseView screenshot and the
saved isolated ESP bench capture from **2026-10-11**. It explains electrical
timing, UART bytes and Cansim's packet checks. It is not permission to power,
open, reset, flash or control hardware.

## 1. Read the screenshot

![PulseView: gateway TX bits and hexadecimal bytes during a capability reply](images/pulseview-uart-capability-reply.png)

This is a real operator-supplied screenshot, not simulated data. Only this
small learning illustration is versioned; the full waveform and host captures
stay local under the [corpus policy](../engineering/trace-corpus-policy.md).

| Display | Meaning in this capture |
| --- | --- |
| Time axis, for example `+5827800 µs` | Approximately 5.828 seconds after capture start, not wall-clock time. |
| TX0 / GPIO1 | Gateway ESP output toward the USB bridge/laptop. |
| RX0 / GPIO3 | Laptop/USB bridge output arriving at the gateway ESP. |
| Square waveform | Sampled digital high/low classification, not an analogue voltage measurement. |
| Blue TX bits | UART-decoded data bits in transmission order. |
| Purple TX data | Hexadecimal bytes reconstructed from those bits. |
| `S` and `T` | Start and stop annotations. |

The screenshot is zoomed into the **reply**. RX0 is idle here because the
request happened earlier; a flat line in this view does not mean the full
capture contains no request. Trace/background colours are display choices,
not proof of an error or electrical voltage.

Our unit's printed channels start at CH1, whereas the saved channels are D0/D1:

| Physical lead in this experiment | Saved channel | Probed gateway pin |
| --- | --- | --- |
| CH1, red | D0, renamed TX0 / GPIO1 | TX0 / GPIO1 |
| CH2, brown | D1, renamed RX0 / GPIO3 | RX0 / GPIO3 |

That is an experiment-specific mapping, not a universal wire-colour convention.
GND was attached to the shared isolated bench ground. No supply/CLK lead was
used. The clone's input ratings remain undocumented; successful decoding does
not certify safe input voltage. Follow the
[probe preflight](../../hil/docs/logic-analyser-getting-started.md) before any
new attachment, never probe CANH/CANL directly with this UART arrangement.

## 2. Learn the timing and bit order

The firmware uses **115200 baud, 8 data bits, no parity, one stop bit**,
non-inverted, least-significant bit first (8N1). UART has no separate clock
wire; transmitter and receiver agree on timing. Idle is high and the start
bit is low. See [sigrok's UART decoder reference](https://sigrok.org/wiki/Protocol_decoder:Uart).

For byte `0x02`, decimal 2:

```text
Usual written binary:          00000010
Data bits on the wire:         0 1 0 0 0 0 0 0  (least significant first)
Whole UART character:  start 0 | data bits above | stop 1
```

The blue row represents the eight data bits, not the complete UART character.
Consecutive zero bits make one long low interval; an edge is not required for
every bit. The decoder samples using the agreed bit duration.

| Quantity | Calculation | Result |
| --- | --- | --- |
| Bit duration | 1 / 115200 seconds | About 8.68 µs |
| Character duration without extra idle | (1 start + 8 data + 1 stop) / 115200 | About 86.8 µs |
| Sample interval | 1 / 2000000 seconds | 0.5 µs |
| Samples per bit | 2000000 / 115200 | About 17.36 |
| Full acquisition | 20000000 samples / 2000000 per second | 10 seconds |

Try these exercises **on the saved capture**, without running hardware:

1. Zoom into the first `02`; count its eight blue data bits and find start/stop.
2. Place cursors around one bit-cell-width pulse: expect approximately 8.7 µs.
3. Measure a complete start-to-stop character: expect approximately 86.8 µs.
4. Zoom out to the full acquisition and locate the earlier request on RX0.
5. Change only the display between hex and decimal: `02` becomes `2`; the
   underlying waveform does not change.

The 0.5-µs sample spacing limits edge-time precision. This digital capture does
not establish analogue voltage margins, ringing, CAN reflections or motor motion.

## 3. Bytes are not yet a CAN frame

```text
GPIO high/low samples → UART bytes → COBS/CRC-32C gateway packet
                                     → validated capability or CAN observation
```

The repeated `02`/`01` values in the screenshot are encoded **serial packet
bytes**, not automatically CAN IDs, positions or commands. Cansim's
[packet contract](../architecture/gateway-packet-v1.md) specifies:

1. A binary header: version, packet type, flags, request ID and payload length.
2. Payload bytes, followed by a CRC-32C checksum.
3. COBS encoding, which removes zero bytes from the encoded body.
4. A final `00` byte marking the packet boundary.

UART start/stop bits delimit a **character**. The `00` delimiter identifies a
**gateway packet** spanning multiple characters. CRC-32C detects accidental
corruption; it is neither authentication nor permission to transmit CAN.

For this run, the 16-byte host request was:

```text
02 01 02 01 02 01 01 01 01 01 05 F0 9D 87 8E 00
```

After removing COBS, it contains version 1.0, type `01` (capability request),
flags 0, request ID 1, payload length 0 and CRC bytes `F0 9D 87 8E`.
The first encoded `02` is therefore not the decoded version field.

## 4. Where to see this in the code

Use these function names in VS Code search; they survive shifting line numbers.

| Question | Code to inspect | What to notice |
| --- | --- | --- |
| What request do we construct? | [`capability_request`](../../crates/cansim-physical/src/gateway_device_payload.rs) | V1, CapabilityRequest, flags 0, nonzero request ID, empty payload. |
| Where does the host send it? | [`Esp32H2GatewaySerial::begin_capabilities` and `write_packet_or_reset`](../../crates/cansim-esp32-serial/src/lib.rs) | Construct the request, encode it, then write/flush through the single serial owner. |
| How do fields become wire bytes? | [`GatewayPacketCodec::encode`](../../crates/cansim-physical/src/gateway_packet.rs) | Little-endian fields, CRC-32C, COBS, final zero. |
| How do we check received bytes? | [`decode_framed`, `decode_encoded`, `GatewayPacketStreamDecoder::push`](../../crates/cansim-physical/src/gateway_packet.rs) | Buffer across reads; validate COBS, checksum, version/type/flags and exact length. |
| How does a packet become a capability? | [`decode_capability_report`](../../crates/cansim-physical/src/gateway_device_payload.rs) | Validate payload and correlation before constructing typed evidence. |
| Where are the original host bytes logged? | [`DiagnosticSerial::read`, `DiagnosticSerial::write`, `CaptureSnapshot::write_text`](../../crates/cansim-esp32-serial/src/diagnostics.rs) | Record actual read bytes, offered write bytes and accepted counts, with bounded retention. |
| Where are firmware UART settings and output? | [`h1_gateway_uart_start_protocol` and `h1_gateway_uart_write_packet`](../../hil/firmware/h1-gateway/main/h1_gateway_uart_espidf.c) | GPIO1/3, 115200/8N1; encode a complete packet before UART output. |
| Where is the gateway reply constructed? | [`h1_gateway_session_receive_packet`](../../hil/firmware/h1-portable-cores/src/gateway_session.c) | Validate the capability request and build a correlated response. |
| Where is the equivalent C packet codec? | [`gateway_packet.c`](../../hil/firmware/h1-portable-cores/src/gateway_packet.c) | Firmware-side packet encoding/validation. |

Start with Rust `encode`: it is a small, readable bridge between the protocol
contract and the bytes you see in PulseView. Next read `decode_encoded` to see
why corrupted bytes are rejected instead of becoming plausible status data.

Existing software tests can be run without hardware:

```sh
cargo test --locked -p cansim-physical --test gateway_packet_contract --offline
cargo test --locked -p cansim-esp32-serial --offline sends_only_capability_request_and_maps_fragmented_capability_report
```

These check generated/reference packets and fragmentation, not this entire
physical recording. My waveform-to-diagnostic equality comparison was a separate
offline analysis; it is **not yet a permanent automatic waveform regression**.

## 5. Repeat the offline byte inspection yourself

The originals are local, ignored files under:

```text
hil/artifacts/logic-analyser/2026-10-11/post-reset-1Isxzl/
  waveform.sr   full sampled waveform
  waveform.pvs  PulseView setup
  host.diag     original host I/O prefix
  host.log      interpreted state and run result
```

From the repository root, use the installed local CLI (removed by `cargo clean`):

```sh
capture_dir="$PWD/hil/artifacts/logic-analyser/2026-10-11/post-reset-1Isxzl"
target/cansim/sigrok-prefix/bin/sigrok-cli --dont-scan \
  -i "$capture_dir/waveform.sr" \
  -P 'uart:rx=RX0 / GPIO3:baudrate=115200:data_bits=8:parity=none:stop_bits=1' \
  -B uart=rx | od -An -v -tx1
```

This reads a **file**, not the serial port or analyser. Here the decoder's
`rx=` means its input slot, regardless of the ESP's physical direction.
Repeat with `rx=TX0 / GPIO1` to inspect the gateway reply. Use saved channel
names, not numeric `0`/`1`: this build reports unknown channel names on stderr
but can still exit zero. Inspect errors and require nonempty expected output;
pipeline success alone is not proof of decoding.

Open `host.diag` in VS Code. Rows have:

```text
ordinal  call-start-us  call-end-us  operation  outcome  hexadecimal-bytes
```

Compare the RX0 decoded bytes with the first `write ok:16` row. Only `ok:N`
establishes that the host API accepted N bytes; the independent RX0 capture
establishes their appearance at the probed pin.
Compare TX0 with **both** successful read rows concatenated: this run split
the reply into 1 byte (`02`) and 53 bytes. An OS read boundary is not a packet
boundary. Do not concatenate offered suffixes from failed/short writes as if
they all reached the device. See the
[diagnostic format](../../hil/docs/h2-duplex-verification.md#original-byte-startup-diagnostic-capture).

## 6. What this run established

Offline UART decoding of the full 10-second file found:

| Direction | Decoded bytes | Comparison |
| --- | ---: | --- |
| Laptop → gateway, RX0 | 16 | Exact match to the successful host write |
| Gateway → laptop, TX0 | 54 | Exact match to the concatenated successful host reads |

RX0 transitions occurred from approximately 5.8246045 to 5.825988 seconds;
TX0 transitions from 5.8277265 to 5.8324055 seconds in the analyser clock.
These are edge bounds, not complete character bounds or measured CAN latency.
The analyser, diagnostic wrapper, worker receipt and device timestamps have
different origins: never subtract them without an established alignment.

`host.log` retained one Classic-CAN capability at nominal 500000 bit/s, with
no received motor-status facts and no reported fault latch. The diagnostic
export retained 90 I/O calls / 70 bytes with `truncation=None` and a finished
export marker. The bench exited 1 because the capability/status acceptance
condition was not fully satisfied: **capability was present; status was absent**.

This establishes one bidirectional gateway UART exchange, not CAN wiring/ECU
status acceptance, actual loaded firmware identity, TX authority, servo motion
or a repair of the earlier missing-reply/malformed-prefix incidents.
Five earlier manual button presses produced five ROM boot outputs; that does
not establish spontaneous resets or explain this run's device timestamp.

## 7. Leaving the bench for the evening

Keep the servo disconnected/unpowered. Save the full `.sr`, setup and host
files, then let any bounded capture finish and close an active session normally.
Do not force-kill a serial owner to free a port.

The recommended unattended state is **unpowered**: disconnect USB power from
both ESPs and the analyser, and any independent bench supply. Leave the CAN
wiring and probe clips assembled if stable and unable to short adjacent pins.
Remove loose exposed connections if they cannot be kept secure. With a shared
hub, disconnect its upstream connection only if no independent hub supply keeps
these devices powered. Do not leave one interconnected device powered and assume
the others cannot be back-powered through signal connections.

No soldering or rewiring is needed simply to log off. Disarmed, app exit and
a lost link are not independent actuator-stop proof. For any later powered
actuator work use the [safety contract](../safety/physical-bus-and-automation.md)
and [servo preflight](../../hil/docs/servo-actuator-preflight.md).

Next session: freshly confirm wiring/roles/ownership; investigate missing ECU
status before Arm/target/servo testing. Do not use resets/retries to hunt for a
passing outcome.
