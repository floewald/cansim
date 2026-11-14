# First physical wire3 FD64 receipt

Base synchronized main `997adf83608b4a74fbc23931dd20d62da2cc686a` (PR156),
identical tree to reviewed `9a8af37`. This is the next tracer proof before native
Run/MCP activation, not an endurance campaign or a Classic-fault investigation.

## Current preparation — no physical mutation yet

Gateway bridge `5B90037250`, expected MAC `10:bd:a3:df:5d:58`; ECU bridge
`5B90037242`, expected MAC `10:bd:a3:df:5c:f8`. Both current Mac endpoints were
present and an ownership check reported no owners. Recheck immediately before
physical action. Operator confirmation of the unchanged powered isolated pair,
Click wiring/termination/STB/common ground, analyser probes and absent actuators
is pending. Do not turn that pending question into permission or proceed based
only on this document.

The previously verified SDK receive and finite telemetry builds were repeated;
their application image hashes remain:

- Gateway `a7e6cf636fba3c4dcc842308c5e37588f013a55eaba0ee463773611485b5d0a9`.
- ECU `83cec284f8731148a9bc3da0f2d6f590c856c633c5e19bf77b72eba5be27cac8`.

An ignored local prepared package is at
`target/c5-fd-reference/commissioning-wire3-20261114/manifest.json`, with the
source hashes, SDK/compiler identity, exact bootloader/partition/app offsets,
ELFs and immutable copies. Validate the package hashes before use; no silent
substitution or rebuild. Source code is unchanged by the commissioning command.

## One bounded test after current preflight

Use the [HIL route](../../.agents/skills/cansim-hil-verify/SKILL.md),
[physical safety contract](../safety/physical-bus-and-automation.md), verified
[C5 board mapping](../../hil/firmware/c5-fd-reference/bench/README.md),
[wire3 command](../user-guide/c5-wire3-commissioning.md), and
[finite telemetry procedure](../../hil/firmware/c5-fd-reference/telemetry/README.md).

1. Recheck role/port ownership and prepared image hashes. Flash only the named
   C5 targets with chip/MAC checks, the generated exact image offsets and write
   verification. No whole-chip erase, eFuse changes or reset-retry loop. Both
   profiles remain CAN-inactive at boot.
2. Create a new local evidence directory. Record exact source/image/tool hashes,
   current mapping and host timestamps. Start one 24 MHz, 240 M sample analyser
   capture (ten seconds). Confirm actual sample receipts before the serial test;
   a launched process alone is not acquisition proof. No additional long window
   to wait for operator timing: the following sequence is programmatic.
3. Start the shared gateway command with explicit selected port, isolated/no-
   actuator assertions, 5000 ms capture and a new archive destination. Wait for
   its structured `ready` event. Missing/faulted Ready aborts ECU authorization.
4. Invoke the existing finite ECU runner once, with exact MAC/ELF and a new audit.
   It durably audits its fresh sequence, value and all twenty payloads before
   PREP/GO. Do not repeat PREP/GO or reset after a fault. It closes its own ECU
   resource; gateway capture independently ends with one Stop and archive export.
5. Preserve all outputs even on failure. Inspect the original saved receipt
   through the Rust reader. Compare the twenty admitted standard-ID `0x512`
   FD+BRS/DLC15 payloads in order against the ECU authorization, including every
   byte and index 0..19. Require no omitted frame projection, clean source Stop
   and exact profile. Keep ECU controller completion, gateway observation,
   recorded bytes and analyser decoding as separate claims.
6. Stop on any mismatch/timeout/controller fault; no automatic second run.
   Record cleanup/remaining uncertainty, not inferred physical silence. A new
   run or recovery after failure needs an explicit bounded follow-up.

The ten-second analyser window is independent derived wire evidence; its saved
samples must be complete. The existing protocol-1 two-frame verifier is **not**
a twenty-frame verifier. Decode the new capture at 500k/2M and compare all bytes
without relabelling the earlier request/reply result. Software-intake clocks are
not hardware timestamps. No claim of sustained throughput, analogue quality,
long-term reliability, actuator motion or a fix for the Classic incident.

## Next implementation

Once this tracer is accepted, connect C5 as a distinct configured capture
provider through the same shared background owner for native Run and AI/API.
Preserve the existing guarded-v2 profile; do not dispatch C5 through it. FD
configuration must retain nominal/data rates and full payloads without silently
projecting Classic-only settings. Physical AI authority must remain explicit
and separate from virtual control. Continuous recording and application TX are
later bounded outcomes, not implied by this proof.
