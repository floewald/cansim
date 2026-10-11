# Malformed startup prefix — 2026-10-10

Small approved original-derived host-ingress fixture:
[startup-2026-10-10-prefix.hex](startup-2026-10-10-prefix.hex).
The file contains whitespace-separated hex bytes, not a packet or CAN frame.
User approved the replay regression on 2026-10-10 after the four-byte retention
proposal. No CAN signal payload, identifiers or device metadata are promoted.

Extracted unchanged from the first successful read (I/O 3, wrapper monotonic
2615–2639 µs) in local `target/cansim/h2-startup-2026-10-10-rx-02.diag`.
Original SHA256: `ad4a8913d87f46346f3d52534dd8e202f55c25ab1feeb4528f8b95180e35890e`.
Captured source: `4ed943232a84efc87ee109d4ae577cfadaf038c9`.
Full original remains ignored/local; fixture is a copy, not an edited original.

Operator-confirmed isolated gateway `0001`, ECU `6`, Classic CAN 500000 bit/s,
GPIO21 CTX / GPIO22 CRX, shared board ground, onboard termination (~60 Ω
previously measured), servo disconnected/unpowered. Receive-only; only gateway
USB/UART opened. No Arm, target, flash or intentional reset. Last recorded
normal receive-only gateway/servo-disabled ECU restoration was firmware source
`cb677cb42883133fcad25b734a8b166c334a67a7` with ESP-IDF
`b774170ff46c393eeb5e495ea37936038d3f4f4f`; installed images are not live attested.

Expected: exactly two `CobsMalformed` candidates. Code bytes demand three and
seven following bytes respectively, absent before each delimiter. Following
generated envelopes in tests are **synthetic valid tails**, not original
hardware data. Fragmented/scripted replay verifies rejection, tail retention
and continued control lockout; it does not prove the byte origin, physical
delivery, an ECU fault, actuator safety or successful startup recovery.
See the [fault tree](../../docs/plans/startup-capture-findings.md).
