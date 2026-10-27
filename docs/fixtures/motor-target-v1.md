# `motor-target-v1` fixture boundary

## Purpose and status

`motor-target-v1` is the separate target-position fixture for Cansim's first
physical ESP32 demo. It does not change the implemented `motor-v1` fixture:
that older fixture retains its direction/speed command and CAN-FD status
meaning, so its virtual traces and recordings stay interpretable.

The first implementation supplies a pure fixed-step position plant, strict
Classic-CAN codecs, a small ECU state holder, byte-contract tests, and a
deterministic virtual-bus scenario. A desktop panel, serial gateway, physical
recording, and ESP32 firmware remain future H1 slices.

The [WT1 workspace tracer](../plans/python-defined-motor-workspace.md) now adds
an opt-in checked virtual status period of 10..1000 ms in 10 ms increments.
The default remains 100 ms; plant/input stays 10 ms and heartbeat 500 ms. It
changes no CAN payload or ESP firmware setting. The remaining H1/H2 product
status above is historical; consult [current-work](../plans/current-work.md)
for deployed/guarded progress rather than inferring pending firmware from this
original fixture foundation description.

The opt-in [cyclic workspace](../plans/python-cyclic-motor-workspace.md) adds
one periodic controller wake-up on the same virtual scheduler. It stages the
latest target, sends at period-aligned deadlines only after input exists, and
groups received frames by their strictly-future eligible plant tick. A new
command sent exactly on a tick cannot enter an older eligible receive batch.
Default one-shot behavior/wire bytes and physical firmware stay unchanged.

## Mechanical meaning

- Position has the inclusive range `0..=1000` visible ticks.
- The plant starts disabled at position `0` (minimum end stop).
- On every deterministic 10 ms tick an enabled plant moves at most one visible
  tick toward its stored target: 100 ticks/second.
- It clamps at `0` and `1000`; it has no real motor, PID, inertia, current,
  torque, temperature, ripple, or fault model.
- A valid Stop command makes the ECU disabled and replaces the stored target
  with its current position. It therefore holds rather than returning to zero.

## Exact Classic-CAN identities and payloads

All identifiers below are **standard 11-bit Classic CAN data frames**. An
extended identifier with the same displayed number is unrelated fixture
traffic. Wrong forms or payloads at an addressed identifier are rejected and
must not mutate ECU/plant state.

| Message | Identifier / DLC | Byte contract |
| --- | --- | --- |
| `MotorCommand` | `0x100`, DLC 3 | Bytes 0--1: target `u16` little-endian, `0..=1000`. Byte 2: bit 0 enables movement; bits 1--7 are zero. If disabled, the target bytes must both be zero. |
| `MotorStatusClassic` | `0x101`, DLC 8 | Bytes 0--1 actual position `u16` LE; bytes 2--3 stored target `u16` LE; byte 4 flags: enabled/moving/at-min/at-max in bits 0--3, remaining bits zero; byte 5 rolling counter; byte 6 fixed rate `100`; byte 7 zero. |
| `MotorHeartbeat` | `0x102`, DLC 2 | Byte 0 ready state `0x01`; byte 1 rolling counter. |

Both counters begin at zero after ECU boot and increase modulo 256 for each
published frame of their respective type.

## Examples

An enabled target of 725 is `0x100` with bytes `d5 02 01`. A Stop is `0x100`
with bytes `00 00 00`. After 100 ms of movement from zero toward 725, the
first status is `0x101` with bytes `0a 00 d5 02 03 00 64 00`: actual position
10, stored target 725, enabled and moving flags, counter zero, rate 100.

The fixed fixture is a learning and integration asset, not an automotive
database or a generic actuator model. Its explicit version name must travel
with later recording metadata so bytes are decoded with their own fixture's
meaning.

## Managed recording seam

The fixture's explicit `_with` transmission/advance methods route controller,
cyclic, status and heartbeat emissions through an application-supplied callback.
Existing direct APIs preserve their previous behavior. A recording lifecycle
callback composes create/drain/finalize around the same session; it is not a
second scheduler or permission to emit around managed admission. A failed
emission/Advance may already have changed time/model state or emitted earlier
facts. It is not a whole-tick transaction or automatic retry boundary.

The finite application recording foundation persists private-v1 profile tag2
(`MotorTargetV1`), distinct from the generic Classic/FD tag1. Header/manifest
integrity covers the tag; reader snapshots refuse a changed profile. An older
reader that does not know tag2 must refuse it, not guess a decoder from CAN ID.
This is a private format discriminator, not a new public interchange format.
UI/MCP managed save/reopen remains pending the
[recording integration checkpoint](../plans/modern-mcp-and-managed-virtual-recording.md).
