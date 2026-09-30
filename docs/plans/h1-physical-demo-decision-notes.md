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
- Reboot, disconnect, configuration change, controller fault, explicit
  disarm, or expiry invalidates the grant. Receive-only observation needs no
  grant.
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

### Vector after the demo

- Keep a Vector XL adapter as a later, optional native adapter.
- Its first slice is capability/channel discovery and receive-only
  trace/recording. Armed transmit is a later safety-gated slice.
- Exact hardware model, piggy/transceiver, driver, licence, and OS support
  must be discovered before promising compatibility.

## Remaining decisions before H1 implementation planning

| Order | Decision | Why it cannot be guessed later |
| ---: | --- | --- |
| 1 | First motor-wire/panel/recording contract | Fixes the small Classic-CAN command/status fixture, UI control meaning, recording source metadata, and H2 acceptance evidence. |

These decisions are intentionally enough for the demo. They do not gate CAN FD,
CAN XL, LIN, Vector, Ethernet, general panels, ARXML, or production use.

## Implementation readiness

After the four decisions, write one reviewable H1 plan with an evidence matrix
and obtain its targeted safety/semantics review. Then implement in small slices:

1. Rust physical adapter contracts and host tests.
2. Gateway protocol codec plus device safety state machine host tests.
3. ESP32 gateway and motor-ECU firmware using the already proven H0 wiring.
4. Opt-in desktop physical session, Motor Bench panel, recording, and analysis
   integration.

Each slice remains virtual-testable where possible; the isolated bench supplies
only the final hardware evidence.
