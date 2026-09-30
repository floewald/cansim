# H1 physical-demo decision notes

**Status:** candidate discussion record; not an ADR, wire specification, or
permission to start physical gateway implementation.

## Goal

Reach the first Cansim-connected, isolated ESP32 Classic-CAN demo:

```text
Cansim motor panel → explicit bench arm → USB gateway → real CAN
→ ESP32 motor ECU → physical trace → recording → linked analysis chart
```

The completed H0 ping/pong tracer proves the two-board electrical path. It is
not gateway, motor, CAN FD, recording, or Cansim desktop evidence.

## Discussed direction

### Adapter architecture

- Use shared adapter/session coordination with typed protocol modules and
  adapter implementations, not a universal frame.
- An adapter exposes one or more named channels. Every channel has a
  protocol-specific capability object.
- The first ESP32 has one Classic-CAN channel at 500 kbit/s. Future adapters
  may be SocketCAN, a custom Cansim interface, or a Vector XL adapter.
- Vendor driver and FFI details remain at the adapter edge; the Rust domain
  must not import them.

### Protocol scope

- CAN Classic, CAN FD, CAN XL, LIN, Automotive Ethernet, and FlexRay have
  distinct transport semantics. They may share narrow session, recording,
  audit, and clock coordination only.
- UDS, J1939, DoIP, and SOME/IP are higher-layer protocols, not adapter types.
- SPI, I2C, UART, GPIO, and analog I/O are potential future device-local
  instrument capabilities. They are not CAN-like network frames.
- Additional protocol lanes are deferred until the first demo and its first
  use reveal a concrete need.

### First physical-demo policy

- A fixture-specific Motor Bench panel is sufficient. It displays current
  position, end-stop/state, a linked chart, physical source/provenance, and a
  clear armed/disarmed state. It is not a general panel system or raw-frame
  console.
- Physical transmission uses `BenchLeaseV1`: an operator-visible bounded bench
  session and a shorter renewable gateway lease.
- A grant is scoped to adapter, channel, protocol, configuration epoch,
  permitted typed command/frame class, rate/burst limit, and expiry.
- The gateway issues an opaque `GrantId` when it arms. Every transmit request
  carries that ID; the gateway atomically checks it against its current
  boot/configuration/scope immediately before enqueueing a CAN transmission.
  It clears or rejects queued transmissions on disarm, expiry, reboot,
  reconfiguration, disconnect, or a hard controller fault. A request ID alone
  is only correlation data and is never transmit authority.
- Reboot, disconnect, configuration change, controller fault, explicit
  disarm, or expiry invalidates the grant. Receive-only observation needs no
  grant.
- For this non-actuating simulated-motor demo, disarm/expiry prevents future
  Cansim-originated transmission but does **not** cancel a target already
  accepted by the motor ECU. The panel says this plainly; its typed `Stop`
  command is the intentional way to hold the simulated plant. A future real
  actuator profile needs its own watchdog/deadman decision and must not infer
  that safety behavior from this bench lease.
- The policy/grant/audit model reserves technical extension points for
  receive-only, one-shot confirmation, restricted test profiles, multiple
  approvals, and approved automation runs. It does not implement identity,
  authentication, cryptography, certification, or compliance features now.

### Physical timestamp and provenance

- Retain both device time and host-receipt time for every physical adapter
  event, and label their provenance explicitly.
- The first ESP32 reports monotonic device microseconds with provenance
  `device-software-receive-time`; it also reports a boot identity and increasing
  stream sequence. This establishes local ordering and deltas, not CAN
  start-of-frame timing or cross-device synchronization.
- The desktop records its receipt time separately for USB/UI diagnostics. It
  must never present that time as CAN wire time.
- A physical chart uses device time only within one continuous device boot.
  Reboot, disconnect, or explicit loss creates a visible boundary/gap rather
  than a fabricated continuous timeline.
- A future professional adapter can report hardware/synchronized timestamps
  through the same shape with different provenance. Cansim does not equate its
  precision with the ESP32's timestamp.

### Physical adapter evidence model

- Use a small typed event vocabulary, not only raw received frames or a generic
  text/error event.
- The first contract includes adapter/channel lifecycle and configuration,
  `ObservedCanFrame`, `TxAccepted`, terminal `TxResult`, controller-state
  changes, `DataLoss`, serial `ProtocolError`, and bounded `GatewayHealth`
  facts.
- A Cansim send intent/audit fact, gateway acceptance, and terminal controller
  outcome remain distinct. A result may be `success`, `failed`, or `unknown`;
  unknown physical outcomes are never automatically retried.
- An observed frame is separate physical evidence. A transmit echo is retained
  only when the adapter explicitly reports it and is linked to its send
  request; Cansim never invents an observation from a TX result.
- Loss is never silent. A loss fact names its source, reason, and known count
  or time range when available. Unknown quantities stay unknown rather than
  being fabricated for a chart or summary.
- UI warnings and summaries are projections. The recording retains typed
  lifecycle, controller, loss, protocol, and audit facts alongside raw frames.

### Gateway serial framing

- Use an adapter-private, versioned binary packet protocol over USB serial:
  binary fields plus CRC-32C are COBS encoded and terminated by byte `0x00`.
- The v1 header carries protocol major/minor, message type, flags, request ID,
  and payload length. Decoded packets are capped at 128 bytes for the first
  Classic-CAN gateway.
- The delimiter permits resynchronization after corruption. Invalid version,
  CRC, length, or oversize input is rejected as a typed `ProtocolError` with
  no CAN side effect.
- Request IDs correlate application requests with gateway acceptance and final
  TX outcomes. Device events additionally use the chosen boot identity, stream
  sequence, and timestamp provenance.
- Human-readable UART logging is not mixed into the binary gateway stream.
  The first gateway reports bounded typed diagnostics/health; the separate H0
  electrical tracer remains available for terminal-oriented wiring diagnosis.
- The codec receives shared golden vectors and host/firmware tests for valid
  packets, fragmented input, corruption, oversize input, and resynchronization.

### First motor fixture, panel, and recording

- Add a separate synthetic `motor-target-v1` fixture for the H1 bench. The
  implemented `motor-v1` direction/speed fixture, its CAN-FD status layout,
  and its historical recordings retain their meaning unchanged. The two
  fixtures share only deliberate plant/test-vector concepts, not a silently
  reinterpreted wire format.
- `motor-target-v1` `MotorCommand` is Standard Classic CAN `0x100`, DLC 3:
  bytes 0--1 are a little-endian target in the inclusive `0..=1000` range;
  byte 2 bit 0 enables motion and bits 1--7 must be zero. When disabled,
  bytes 0--1 must be zero, the ECU stores its current position as target, and
  it holds. Malformed form, DLC, target, disabled payload, or reserved control
  bits are rejected without changing the plant.
- `motor-target-v1` `MotorStatusClassic` is Standard Classic CAN `0x101`,
  DLC 8: bytes 0--1 actual position (`u16` little-endian); bytes 2--3 stored
  target (`u16` little-endian); byte 4 flags (`enabled`, `moving`, `at-min`,
  `at-max` in bits 0--3, bits 4--7 zero); byte 5 is a counter beginning at
  zero after ECU boot and incrementing modulo 256 per status; byte 6 is the
  fixed plant rate of 100 ticks/second; byte 7 is zero. `MotorHeartbeat` is
  `0x102`, DLC 2, at 500 ms: byte 0 is state (`0x01` ready), byte 1 is a
  counter beginning at zero after boot and incrementing modulo 256.
- The ECU moves toward its stored target at a fixed deterministic rate on a
  10-ms tick and publishes status every 100 ms. It deliberately has no PID,
  electrical motor model, torque/current/temperature, ripple, or fault model.
- The fixture-specific Motor Bench panel stages a target with a slider/number,
  sends exactly one typed command on Apply, and offers Stop. It displays actual
  and target positions, state/end stops, source/provenance, arm state, and the
  fact that Disarm ends Cansim TX rather than cancelling an already accepted
  simulated target; it has no arbitrary raw-frame editor.
- Physical recording keeps raw frames, time/provenance, typed lifecycle/loss,
  and arm/TX audit facts. Read-only analysis derives target and actual-position
  series from recorded bytes and links chart cursor, signal value, and raw row.
  It never replays or transmits a physical recording.

### Vector after the demo

- Keep a Vector XL adapter as a later, optional native adapter.
- Its first slice is capability/channel discovery and receive-only
  trace/recording. Armed transmit is a later safety-gated slice.
- Exact hardware model, piggy/transceiver, driver, licence, and OS support
  must be discovered before promising compatibility.

## Remaining decisions before H1 implementation planning

| Order | Decision | Why it cannot be guessed later |
| ---: | --- | --- |
| — | All four H1 decisions are recorded. | Next: adversarial review of the implementation plan, then small TDD slices. |

These decisions are intentionally enough for the demo. They do not gate CAN FD,
CAN XL, LIN, Vector, Ethernet, general panels, ARXML, or production use.

## Implementation readiness

The reviewable H1 plan and its targeted safety/semantics review are complete.
The review verified the explicit non-actuating disarm boundary, atomic
`GrantId` checks, and fixture-version migration. Implement in small slices:

1. Rust physical adapter contracts and host tests.
2. Gateway protocol codec plus device safety state machine host tests.
3. ESP32 gateway and motor-ECU firmware using the already proven H0 wiring.
4. Opt-in desktop physical session, Motor Bench panel, recording, and analysis
   integration.

Each slice remains virtual-testable where possible; the isolated bench supplies
only the final hardware evidence.
