# CAN fundamentals primer

This is a practical map for discussing Cansim. It is not a protocol
specification and does not decide what the first release supports.

## One bus, several frame formats

At the data-link layer, people commonly mean one of these when they say “CAN”:

| Name | Payload per data frame | Identifier forms | What it means for Cansim |
| --- | ---: | --- | --- |
| Classic CAN / CAN CC | 0–8 bytes | 11-bit standard or 29-bit extended | The starting point for the ESP32 bench. |
| CAN FD | 0–64 bytes | 11-bit standard or 29-bit extended | More payload and a faster data phase; common future requirement. |
| CAN XL | 1–2048 bytes | 11-bit priority plus separate addressing information | A distinct future/backbone concern, not an early target. |

The 11-bit and 29-bit variants are not separate buses. They are two identifier
formats. Lower numeric identifiers win arbitration when nodes try to transmit at
the same time, which is one reason the identifier is central to CAN design.

Classic CAN also has a legacy **remote frame**: a node requests another node to
send data. CAN FD does not support remote frames. At the wire level, CAN also
has error and overload frames. Applications generally do not create those;
adapters may report them as status/error events when their hardware exposes
them.

CAN FD keeps the same arbitration idea as Classic CAN, but permits up to 64 data
bytes and may use a faster rate for its data phase. A legacy Classic-CAN-only
node cannot simply share a bus carrying CAN FD traffic: it treats an FD frame as
an error. A CAN FD-capable controller can, however, operate with Classic CAN
frames. This is why adapter and network capability must be explicit.

CAN XL is newer and designed for much larger payloads and higher throughput. It
should influence our long-term vocabulary, but supporting it would need separate
hardware, transport, capture, and UI work.

## Things often called “types of CAN” that are actually different layers

- **CANopen, J1939, ISO-TP, UDS, and OBD** are higher-layer protocols carried
  over CAN frames. They are not replacements for Classic CAN or CAN FD.
- **DBC, ARXML, FIBEX, and LDF** describe a network or signals; they are files,
  not bus protocols.
- **High-speed CAN, low-speed/fault-tolerant CAN, SIC, and transceivers** are
  physical-layer/hardware concerns.
- **CAN FD Light** is a constrained special-purpose variant. It is not a
  general-v1 requirement unless a real target calls for it.

## Why an event contract exists

The engine will receive more than “an ID plus eight bytes.” It may receive a
frame, a bus-state change, an adapter disconnect, a recording gap, or a gateway
error. A **CAN frame/event contract** is simply the documented vocabulary shared
by the simulator, recorder, UI, and hardware adapters. It answers questions
such as:

- Was this a Classic, FD, or eventually XL frame?
- Is the identifier standard or extended?
- Did the frame arrive from the bus, originate locally, or echo after sending?
- Where did its timestamp come from, and how precise is it?
- What happened if an adapter dropped frames or went bus-off?

Without this vocabulary, two transports can look compatible while silently
disagreeing about time, direction, or failures. It is a design contract, not a
promise to implement every frame format immediately.

## The scope decision we made

| Option | Benefit | Cost/risk |
| --- | --- | --- |
| Classic-only model and implementation | Smallest first tracer bullet | Later FD support changes core data and recording assumptions. |
| FD-aware model, Classic-only first implementation | Preserves a migration path while the ESP32 bench stays simple | Slightly more up-front model design. |
| Active Classic and FD support in the initial virtual workbench | Useful for the confirmed CAN-FD work environment | Needs FD-capable adapters for later physical validation. |

Cansim selected the third option for its **virtual** workbench: the core,
simulator, trace, recording, and replay support both Classic CAN and CAN FD.
The available ESP32 bench remains Classic CAN only; physical CAN FD is
explicitly unvalidated until suitable hardware is available. See
[ADR 0002](../adr/0002-classic-can-and-can-fd-virtual-scope.md).

## Cansim's first frame-model boundary

For its first application-facing CAN value, Cansim supports three explicit
forms: Classic data, Classic remote, and CAN FD data. That covers the normal
data traffic plus the legacy Classic remote request without implying that every
adapter or ECU has the same remote-frame behavior.

Error/overload behavior remains controller/adapter evidence, not ordinary
application frames. CAN XL is deliberately outside the model for now. There is
no generic `Other bytes` escape hatch: if an adapter sees something outside the
model, it must keep that fact explicit rather than treating it as normal
traffic. The small future extension path is documented in
[the frame-forms decision brief](../plans/can-frame-forms-decision-brief.md)
and [ADR 0005](../adr/0005-v1-can-frame-forms-and-extension-seam.md).

## Termination and signal reflections

CANH and CANL form a differential transmission line, not merely two ordinary
logic wires. When a fast signal edge reaches an unterminated end of that line,
part of its energy reflects back along the cable. Reflections can distort the
edge seen by a receiver, especially as cable length, bitrate, stubs, or the
number of nodes increase. That can lead to bit errors even when every node's
CAN controller is configured for the same nominal bitrate.

The usual high-speed CAN topology places one **120-ohm termination resistor
between CANH and CANL at each physical end of the main bus**:

```text
CANH  o-------------------------------o  CANH
       |                               |
      120 Ω                           120 Ω
       |                               |
CANL  o-------------------------------o  CANL
```

The two 120-ohm resistors are electrically in parallel, so an unpowered meter
connected between CANH and CANL reads approximately 60 ohms. The resistor has
no polarity: either leg may connect to CANH. It does **not** go in series with
CANH or CANL; each resistor bridges the two lines locally.

### Reading the power-off resistance check

Measure only with every node unpowered. The reading includes every termination
path currently connected to the bus, so it is a quick topology check rather
than a complete electrical certification.

| Power-off CANH ↔ CANL reading | Typical meaning | Likely behaviour if left unchanged |
| --- | --- | --- |
| About 60 ohms | Two 120-ohm endpoint terminators in parallel. | Normal intended high-speed CAN topology. |
| About 120 ohms, or higher/open circuit | Only one terminator, or none. | An end is under-terminated; signal edges reflect/ring. A short low-rate bench may appear to work, then become unreliable as cable length, bitrate, stubs, or noise increase. |
| About 40 ohms | Three 120-ohm paths in parallel. | The bus is over-terminated: transmitters see extra load, differential voltage margin falls, and errors become more likely. |
| About 30 ohms | Four 120-ohm paths in parallel. | Even more excessive loading; do not treat a briefly working bus as correctly terminated. |
| Near zero ohms | CANH and CANL are directly shorted, perhaps by a jumper or breadboard mistake. | Do not power the bus. Find and remove the short. |

Small deviations around 60 ohms are normal because resistor tolerances and the
meter itself are not exact. The test does not prove bitrate compatibility,
ground reference, CANH/CANL routing, waveform quality, acknowledgement, or
that a controller can communicate; it only gives strong evidence about the DC
termination network.

For Cansim's short isolated two-ESP32 bench, the two boards are the physical
ends, so the completed bus needs one 120-ohm path at each end. That path can be
an external resistor or a resistor already present on a transceiver module; do
not install another one merely because the component data sheet mentions a
typical topology. A workplace vehicle network may
appear to have only one visible resistor because its other endpoint terminator
is built into another ECU, a harness, or a CAN interface. Do not add an extra
terminator to a bus without knowing its existing termination.

Termination primarily controls reflections; it is not a general cure for
electromagnetic noise. Twisted-pair routing, short stubs, sensible grounding,
and an appropriate physical environment also matter.

## Further reading

- [From CAN frames to signal analysis](trace-and-signal-analysis.md)
- [CiA: CAN data-link layer generations](https://www.can-cia.org/can-knowledge/can-data-link-layer-generations)
- [CiA: CAN FD basic idea](https://www.can-cia.org/can-knowledge/can-fd-the-basic-idea)
- [CiA: CAN XL overview](https://www.can-cia.org/can-knowledge/can-xl)
