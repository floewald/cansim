# H1 first physical motor demo — implementation plan

**Status:** H1 foundation, packet envelope, deterministic fake-gateway
contract seam, and portable C gateway/motor-ECU cores are implemented. The reviewed deep-lane plan's explicit
non-actuating disarm boundary, atomic `GrantId` checks, and separate fixture
version remain fixed. H1.1d now provides guarded ESP-IDF wrapper foundations:
separate named projects, safe no-TWAI images, and role/port/isolated-bench
command gates. It is still not a HIL change: USB packet mapping, scoped grants,
physical event/recording integration, and the final controlled run remain open.

## Outcome

Deliver one opt-in, isolated two-ESP32 Classic-CAN demonstration:

```text
Motor Bench panel stages target 725
→ operator arms the known ESP32 bench
→ Cansim sends one typed MotorCommand
→ physical motor ECU moves toward 725
→ gateway reports real status/heartbeat frames
→ Cansim traces, records, reopens, and charts target versus actual position
```

The virtual motor remains the normal test/demo target. The hardware path is
explicitly selected and armed, and its output is separately identified as
physical adapter evidence.

## Non-goals

- CAN FD, CAN XL, LIN, Ethernet, Vector, SocketCAN, vehicle/company-bus use,
  generic hardware control, or arbitrary raw CAN sending.
- General panels, DBC/ARXML-derived signals, CAPL compatibility, physical
  replay, perfect wire timestamps, representative load, or lossless-capture
  claims.
- Authentication, identity, signatures, multi-party approval services,
  certification, or a medical-device claim.
- Changes to the completed H0 electrical tracer. H0 remains the separate
  terminal-oriented wiring diagnostic.

## Fixed demo contract

### Bench

- Two current ESP32/SN65HVD230 nodes, isolated from every other bus.
- One gateway USB channel, one physical Classic-CAN channel, 500 kbit/s.
- Gateway boot defaults to TX-disarmed and exposes one `BenchLeaseV1` scoped
  grant. Gateway lease is short and renewable only while the bounded desktop
  Motor Bench session is valid. On arm it issues an opaque `GrantId`, bound to
  its boot identity and configuration epoch; every send presents it and the
  gateway validates it atomically immediately before CAN enqueue.
- Disarm/expiry invalidates the `GrantId` and clears or rejects queued sends.
  It prevents new Cansim TX, but does not claim to stop a target already
  accepted by this non-actuating simulated motor ECU. Stop is an explicit
  typed command while armed. A real actuator needs a separately designed
  watchdog/deadman profile.

### Motor messages

| Message | Form | Bytes | Meaning |
| --- | --- | --- | --- |
| `MotorCommand` | Standard Classic CAN `0x100`, DLC 3 | bytes 0–1 target `u16` LE; byte 2 control | Bit 0 enables motion; bits 1–7 zero. Target `0..=1000`; disabled requires zero target and holds current position. |
| `MotorStatusClassic` | Standard Classic CAN `0x101`, DLC 8 | actual `u16` LE; stored target `u16` LE; flags; counter; fixed rate; zero | Status at 100 ms. Flags bits 0–3: enabled/moving/min/max; bits 4–7 zero. Counter starts at zero after boot and wraps. Rate byte is 100 ticks/s. |
| `MotorHeartbeat` | Standard Classic CAN `0x102`, DLC 2 | ready state; counter | Byte 0 is `0x01` ready; counter starts at zero after boot and wraps; every 500 ms. |

The physical ECU runs a fixed 10-ms target-following plant at 100 ticks/second.
It clamps at `0` and `1000`. It must not add motor-electrical realism in this
slice.

## Architecture boundaries

```text
Motor Bench UI
  → application physical-session / TxPolicy / audit
  → typed CAN physical-adapter port
  ← ESP32 serial adapter (COBS + CRC boundary)
  ← gateway firmware ↔ Classic CAN ↔ motor-ECU firmware
```

- The domain retains typed CAN frames and typed session facts. It receives no
  serial, Vector, USB, or ESP-IDF dependency.
- The application owns adapter selection, channel configuration, policy
  evaluation, bounded session/lease renewal, audit facts, source-aware
  projections, and recording orchestration.
- The serial adapter maps only the selected gateway's versioned packets to the
  physical adapter contract. It reports capabilities rather than inferring them
  from the motor fixture.
- Gateway firmware owns COBS/CRC parsing, device identity/sequence/time,
  controller lifecycle, scope/rate/lease enforcement, and physical CAN I/O.
  It does not decode signals or own the motor.
- Motor-ECU firmware owns the target-following plant and its three fixed
  Classic-CAN messages. It has no desktop serial protocol.
- Extend the current private virtual-only recording path deliberately; do not
  label a physical attempt as `VirtualCaptureProfile` or weaken its existing
  virtual truth claims. The physical recording source/profile and recovery
  semantics need their own bounded, tested extension.

## TDD implementation slices

### 1. Add the separate virtual `motor-target-v1` fixture

Keep the implemented `cansim-motor-v1` direction/speed fixture and its
historical recordings unchanged. Add a new target/enable fixture with the H1
Classic-CAN contract before firmware work. Add failing tests for target
movement, no overshoot, stop/hold, malformed bytes, exact status/heartbeat
bytes, and deterministic replay. A fixture name/version travels with a
recording so old bytes are never decoded as the new meaning.

### 2. Physical adapter and policy contracts

Add typed application/domain-facing contracts for adapter/channel capabilities,
boot identity, device/host timestamps, observed frames, TX acceptance/results,
controller transitions, loss, protocol faults, health, audit, and scoped grants.
The gateway-issued opaque `GrantId` is mandatory for every send and validated
at CAN enqueue, not merely when the host requests it. Test expiry, stale queued
sends, re-arm, reboot, disconnect, configuration epoch mismatch, rate limit,
wrong frame form, and unknown TX outcome. No serial or ESP hardware here.

The first completed foundation is the host-only
[`BenchLeaseV1` policy](h1-bench-lease-policy.md): it tests narrow scoped
admission but deliberately has no controller queue or adapter events yet.

### 3. Gateway packet codec and fake-adapter integration — implemented host seam

Implement the bounded COBS/CRC codec and shared
[golden hexadecimal vectors](../architecture/gateway-packet-v1.md).
Test them in Rust and portable firmware C host tests: valid decode/encode,
fragmentation, concatenation, CRC/version/length/oversize rejection, recovery
at the next delimiter, request correlation, and no CAN effect from bad input.
The deterministic fake now exercises host lifecycle, timestamp, loss, and
reconnect behavior through the real envelope. Its small payload grammar is a
contract-test fixture rather than a serial adapter or firmware specification.

### 4. Separate ESP32 gateway and motor-ECU firmwares

H1.1c now supplies the portable C input to these firmwares: a bounded v1
gateway envelope/classification core and a separate exact `motor-target-v1`
ECU core. Their C host test repeats the shared COBS/CRC golden vector and the
fixture's target-725 status/heartbeat bytes, malformed-header/COBS/boundary
rejection, and motor cadence/counter/end-stop cases; no C↔Rust discrepancy is
known for those vectors. The gateway core boots application-TX-disarmed and has no
arbitrary arm API; a valid envelope cannot create a CAN action. Motor outputs
are only portable frame intents. This does not implement an ESP32 adapter.

Create new named firmware projects rather than extending H0. Keep portable C
cores host-tested; isolate ESP-IDF TWAI/USB serial code in adapters. Implement
TX-disarmed boot, capability response, bounded lease/rate enforcement, fixed
motor codec/plant/status publisher, and controller/loss reporting. Flash only
after host tests and explicit isolated-bench checks pass.

The implemented first wrapper deliberately stops short of a serial payload
specification: `h1-gateway/` starts normal-mode TWAI solely to acknowledge
observed ECU traffic, but has zero controller TX queue slots, no transmit
function, no raw-send command, and no USB parser. `h1-motor-ecu/` accepts only
the fixture command and publishes only fixed status/heartbeat outputs in the
explicit physical profile. Both safe images compile adapter code but never
start TWAI. `h1ctl` requires an exact role and observed local role match for a
physical build; flash/monitor additionally need an exact USB-UART port and
`--isolated-bench`. See the [H1 run record](../../hil/fixtures/h1-run-record-template.md).
The motor wrapper advances its plant from a monotonic 10-ms deadline rather
than each controller-alert loop; bounded catch-up and explicit skip behavior
avoid alert-driven speed-up or unbounded publication bursts. Bus-off latches
fixed-output publication off until board reset. A physical flash never builds:
it consumes a manifest from a prior clean, verified physical build and verifies
role/profile/source/ESP-IDF/local-board/flash-argument plus every `flash_args`
image-target hash (bootloader, partition table, and app) first.

### 5. Physical recording and read-only analysis

Add a physical source-aware recording profile that stores raw facts plus
provenance/audit/loss and exposes bounded immutable pages. Tests must prove
that a source boundary, loss, or unclean prefix is visible and that analysis
does not send, repair, or replay. Decode the fixture's recorded status bytes
into target/actual chart series only as a read-only projection.

### 6. Motor Bench UI and final HIL evidence

Add an explicit physical-session selection flow and one fixture panel: staged
target, Apply, Stop, actual/target state, trace, recording health, and linked
analysis cursor/chart. Make the physical badge, channel/bitrate, provenance,
arm countdown, and Disarm control unmissable. Execute the controlled HIL run
only after all local gates; preserve a local run record and serial/trace
evidence.

## Evidence matrix

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| `motor-target-v1` virtual and physical fixture meanings agree. | Deterministic Rust/C golden command-state vectors and exact status/heartbeat bytes. | Target `1001`, disabled nonzero target, reserved flag, wrong DLC/form leave plant unchanged. | Equal virtual/physical wall-clock timing. |
| Bad USB bytes cannot cause CAN TX. | Codec/state-machine host tests. | CRC/version/oversize/expired grant request rejected before adapter TX port. | USB electrical corruption rates. |
| Physical session is narrowly armed. | Policy/adapter integration tests. | Wrong channel, configuration epoch, message, rate, stale `GrantId`, queued-after-expiry, re-arm, or reboot is rejected/audited. | Authenticated or multi-party authorization; real-actuator deadman behavior. |
| Trace/recording distinguishes physical evidence from virtual facts. | Source-aware recording/analysis tests. | Device reboot, sequence gap, or loss creates a boundary/fact, not fabricated continuity. | Power-loss behavior beyond declared writer semantics. |
| Demo shows real command-to-position causality. | Isolated HIL run record: one arm, target command, status/heartbeat, chart/trace correlation. | Unarmed Apply sends nothing; missing status fails visibly. | CAN FD, high load, vehicle behavior, general panels. |

## Final gates and review

Before each firmware flash: portable C host tests, focused Rust tests, packet
vectors, `cargo xtask check`, and the guarded HIL build/flash commands. Before
the final physical run: verify port ownership, board role, shared ground,
termination, selected channel/bitrate, and TX-disarmed ready state. One
targeted adversarial review checks safety/provenance/recording semantics before
the final implementation gate. The HIL run is a final evidence item, never a
normal development test requirement.
