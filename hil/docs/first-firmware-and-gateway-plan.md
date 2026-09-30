# First HIL firmware and gateway plan

> **Superseded for the physical motor-demo contract.** H0 remains valid
> electrical bring-up evidence. The decision-complete H1 target-position
> fixture, gateway grant, and implementation sequence are now in
> [the H1 physical-demo plan](../../docs/plans/h1-first-physical-motor-demo.md).
> This historical candidate used the older `motor-v1` direction/speed meaning;
> do not implement it as the H1 wire contract.

> **Candidate plan, not runnable firmware.** The serial encoding and exact
> gateway contract remain intentionally open until F1, F2, and F5 are decided.
> This document records a design direction for H1; it is not permission to
> bypass the virtual-first foundation or implement a production gateway.

## Purpose

Turn the available two-board ESP32 setup into a small, honest Classic-CAN HIL
bench for the motor fixture. It must validate physical wiring, controller
behavior, serial framing, and causal message flow. It does not validate CAN FD
on the wire and does not replace Cansim's virtual simulator.

The optional [H0 bench-only ping/pong tracer](bringup-pingpong.md) may be used
first to prove wiring and basic two-way Classic CAN. It has no Cansim serial
protocol or motor behavior and is deliberately not part of this H1 plan.

## Board roles

```text
Desktop Cansim ── USB serial ── Gateway ESP32 ── Classic CAN ── Motor-ECU ESP32
                                     ↑                                  ↓
                              bridge / observation              plant + ECU logic
```

### Gateway ESP32

The gateway is deliberately boring. It:

- accepts framed USB-serial control/command messages from the desktop;
- reports its firmware version, device identity, CAN capabilities, and bus
  state;
- forwards observed Classic-CAN frames and typed error/lifecycle events to the
  desktop;
- sends a CAN frame only while a short-lived, explicitly armed bench session
  is active;
- timestamps received bus events using its own monotonic device clock.

It does **not** simulate the motor, decode DBCs, invent CAN FD behavior, or
make safety decisions on behalf of the desktop application.

Use the clearly labelled Joy-IT ESP-WROOM-32 board as the gateway if its USB
serial connection proves stable; use the less specifically labelled board as
the motor ECU. This is a convenience choice, not a capability claim.

### Motor-ECU ESP32

The second board runs a small fixed motor fixture:

- receives `MotorCommand` from the physical Classic-CAN bus;
- owns the same simple, deterministic position/end-stop rules as the virtual
  `MotorPlant` fixture;
- advances its local plant on a fixed scheduler tick;
- periodically publishes an explicitly Classic-CAN status frame;
- periodically publishes a small Classic-CAN heartbeat;
- optionally exposes only debug logs over its own USB connection.

The host does not need a second serial protocol connection to run the first
HIL scenario.

## What runs on each ESP32

```text
Gateway ESP32
  USB packet parser ──> session / arm state ──> TWAI transmit
          ↑                                         │
          └──── COBS + CRC event encoder <── TWAI receive / error events

Motor-ECU ESP32
  TWAI receive ──> MotorCommand codec ──> command mailbox
                                               │
  TWAI status/heartbeat <── periodic publisher <── 10 ms MotorPlant tick
```

The two firmwares deliberately have different jobs:

| Board | Receives | Sends | Simulates / owns | Explicitly does not own |
| --- | --- | --- | --- | --- |
| Gateway | Desktop control packets; all physical bus traffic; controller errors | Typed serial events; an armed, validated Classic-CAN frame | Adapter state, bounded queues, TX arm lease, timestamps | Motor behavior, panels, DBC decoding, CAN FD emulation |
| Motor ECU | `MotorCommand` and controller lifecycle events | `MotorStatusClassic` every 100 ms; `MotorHeartbeat` every 500 ms | A bounded position-only motor plant and its end stops | A real motor's electrical/mechanical detail, desktop protocol, CAN FD |

The motor plant is intentionally only a learning fixture: a commanded position
change between two end stops. It has no torque, current, voltage, temperature,
inertia, PID controller, or fault model in this first slice. Those can be
added later only when they answer a concrete test or training need.

## HIL network contract: Classic-CAN subset

The desktop-only virtual fixture intentionally has a 16-byte CAN-FD
`MotorStatusFd`. The available ESP32/TWAI and SN65HVD230 hardware cannot carry
it. The physical fixture must use a named **Classic-CAN variant**, never silent
truncation.

| Frame | Proposed form | Logical contents |
| --- | --- | --- |
| `MotorCommand` | Standard ID `0x100`, Classic CAN, DLC 3 | enabled, direction, speed percent; same synthetic command semantics as the virtual fixture. |
| `MotorStatusClassic` | Standard ID `0x101`, Classic CAN, DLC 8 | little-endian position, status bits, speed percent, rolling counter, three zero/reserved bytes. |
| `MotorHeartbeat` | Standard ID `0x102`, Classic CAN, DLC 2 | ECU state and rolling counter, every 500 ms. |

`MotorStatusClassic` and `MotorStatusFd` represent the same high-level motor
state but are separately named/encoded fixtures. Neither is a workplace DBC
definition. The canonical CAN event contract will own their ID/DLC/payload
validation; fixture code must not bypass it.

## Proposed motor behavior

- Initial state: disabled, position `0`, minimum end stop active.
- Range: `0…1000` externally visible ticks; full speed: `100` ticks/second.
- Internally store `0…100000` centi-ticks. At each 10 ms tick, a 1% speed
  command moves one centi-tick, avoiding floating point and slow-speed drift.
- Update: fixed 10 ms local scheduler tick; status: every 100 ms.
- End stops clamp position exactly and stop motion; a reverse command permits
  movement away from the active endpoint.
- Wrong ID form, DLC, payload length, or field values are ignored, counted as
  fixture diagnostics, and never mutate the motor state.
- A desktop HIL assertion compares causal ordering/content and a declared
  timing tolerance, never exact host timestamps.

The future virtual and physical models should share test vectors for command
sequence and expected logical states, but they are not expected to share
identical timestamps or CAN-FD wire output.

## Gateway protocol requirements

The exact wire encoding is intentionally not frozen before the canonical event
and safety contracts. The first protocol must nevertheless provide these typed
messages:

| Category | Required messages |
| --- | --- |
| Discovery | `Hello`, `Capabilities`, `FirmwareInfo` |
| Session | `ConfigureClassic`, `BusState`, `GatewayHeartbeat`, `Disconnect` |
| Safety | `RequestArmTx`, `ArmGranted` with expiry/scope, `ArmKeepalive`, `Disarm` |
| CAN | `SendCanFrame`, `TxAccepted`, `TxResult`, `ObservedCanFrame`, `CanError` |
| Diagnostics | `ProtocolError`, `GatewayHealth`, `DataLoss` |

`SendCanFrame` has a format/flag/payload shape capable of expressing an FD
request so a Classic-only gateway can reject it explicitly with
`UnsupportedCapability(CAN_FD)`. It must never truncate, reinterpret, or put
such a request on the bus. A supported request is Classic CAN with at most
eight payload bytes.

Every desktop request carries an opaque, session-scoped `request_id`.
`TxAccepted` and terminal `TxResult` both repeat it, so a queued, transmitted,
failed, or expired send can be correlated unambiguously. A device-to-host event
or response carries `boot_id`, a strictly increasing `stream_sequence`, a
monotonic `device_time_us`, and explicit timestamp provenance. A desktop
receipt time may be added separately, but must not be presented as bus time.

If the CAN receive or serial-output queue loses data, the gateway emits a
sticky `DataLoss { source, count, first_device_time_us, last_device_time_us }`
when delivery can resume; sequence gaps are also recorded by the desktop. No
loss may be silent. The first bench deliberately makes no high-rate or
lossless-capture claim until that has been measured.

### Encoding options

| Option | Benefit | Cost/risk |
| --- | --- | --- |
| Newline-delimited JSON | Easiest to inspect manually during bring-up. | Ambiguous/error-prone for high-rate traffic; weak binary framing. |
| Versioned binary packets, COBS framing, CRC | Resynchronizes after serial corruption; compact; suitable for traces. | More firmware/host implementation work. |
| Reuse a legacy serial-CAN format | Potential tool interoperability. | May not represent our lifecycle, capabilities, timestamps, or safety needs. |

**Provisional recommendation:** use compact versioned binary packets with
COBS framing and CRC-32C for the actual gateway; permit a separate debug log
UART/USB output rather than mixing human logs with protocol packets.

The proposed `cansim-hil-gateway-v1` packet is:

```text
COBS(
  protocol_major:u8 | message_type:u8 | flags:u8 | reserved:u8 |
  request_id:u32-le | payload_length:u16-le | payload | crc32c:u32-le
) | 0x00
```

Decoded packets are capped at 128 bytes. Bad CRC, invalid version, invalid
length, and oversized packets must be rejected without unbounded allocation or
any CAN side effect. The byte-level protocol is adapter-private; it is not the
same thing as Cansim's canonical domain event model.

## Safe state machine

```text
boot → unconfigured/application-TX-disarmed → configured/application-TX-disarmed
     → desktop requests arm → scoped, expiring application-TX-enabled session
     → disarm / expiry / error / disconnect → application-TX-disarmed
```

The gateway must reject CAN FD requests, oversized payloads, invalid IDs, and
send requests outside an active arm scope. Reboot defaults to application-TX
disarmed. In normal controller mode, it still acknowledges valid traffic from
the motor ECU; that ACK is not a host-command/data-frame transmission.

True controller listen-only mode is electrically passive but does not ACK. It
is useful for diagnosis, not the normal two-node HIL mode where the motor ECU's
periodic status needs an acknowledgement.

An arm request carries the current boot/session nonce and configuration epoch.
Changing configuration, bus-off, expiry, explicit disarm, or a new boot/session
invalidates the arm. Its scope includes that session nonce, selected adapter
channel, Classic bitrate/configuration epoch, expiry lease, and hard rate
limit. Limit the first fixture to one in-flight TX and a hard low rate cap (for
example, 20 frames/second); `TxAccepted` means queued, while `TxResult`
separately reports controller success/failure.

If the desktop loses the link after issuing a physical send, its outcome is
**unknown**. It must not automatically retransmit, because a first transmission
may have actuated the ECU. Within a live session, the gateway may retain a
bounded cache of terminal results keyed by `request_id`; a repeated ID returns
the prior result rather than queueing a duplicate frame. The desktop records
arm/disarm actions and each outbound request/outcome in its hardware audit
trail.

## Wiring assumptions to verify

For each board, connect an ESP32 TWAI TX GPIO to the transceiver data input and
the transceiver receiver output to an ESP32 TWAI RX GPIO. GPIO matrix routing
makes many pins possible; `GPIO21`/`GPIO22` are a reasonable *candidate* pair
after verifying exact board labels and that neither is needed elsewhere.

The SN65HVD230 requires 3.3 V power, common ground, `CANH`, and `CANL`. Its
`RS` pin must be in an intentional mode: logic low selects high-speed operation;
a high level puts the SN65HVD230 in listen-only standby. Actual breakout-board
labels/jumpers must be inspected before wiring. Do not repurpose `RS` as the
normal desktop TX-disarm gate. Use the two endpoint 120-ohm terminators
described in [hardware-inventory.md](hardware-inventory.md).

## Firmware technology: open mini-decision

| Option | Advantages | Trade-offs |
| --- | --- | --- |
| ESP-IDF C | Official TWAI support; lowest bring-up risk; strong diagnostics. | Adds C to a Rust-first project. |
| Rust on ESP32 | One primary language and shared mental model. | Toolchain/driver maturity and flashing/debugging risk must be proven first. |
| Arduino/PlatformIO | Fast beginner bring-up. | Less aligned with a rigorous, reproducible HIL harness. |

**Provisional recommendation:** use pinned ESP-IDF C for the first firmware
tracer, with portable C modules for motor mechanics, codecs, and protocol
parsing. This keeps hardware bring-up low-risk; the desktop/simulator remains
Rust. Confirm it with a tiny two-node TWAI tracer before committing to the full
gateway/ECU firmware.

## HIL milestones

1. Inspect board/module pins and measure the terminated bus before power.
2. Bring up two-node Classic-CAN send/receive with a minimal firmware tracer.
3. Validate gateway discovery, application-TX-disarmed normal-controller
   behavior, and serial framing; test true controller listen-only separately.
4. Validate explicit arm/disarm and one Classic-CAN command frame.
5. Flash the motor ECU; assert command → periodic status → endpoint/reverse
   sequence through the desktop HIL runner.
6. Add disconnect, malformed serial packet, bus-off/error, and reconnect tests.

No **Cansim-connected gateway or motor-HIL** firmware begins until the canonical
CAN event/time subcontract and the HIL message validation rules are approved.
The H0 bench-only tracer is the narrow exception for electrical bring-up.
Firmware tests separate protocol codec, gateway safety state machine, and
ESP-IDF TWAI/serial driver; motor firmware separates receive/codec, command
mailbox, plant loop, and status/heartbeat publisher. The first HIL checks raw
fixture bytes and logical motor fields; DBC decoding is a later
compatibility-lane extension.
