# First physical wire3 FD64 receipt

Base synchronized main `997adf83608b4a74fbc23931dd20d62da2cc686a` (PR156),
identical tree to reviewed `9a8af37`. This is the next tracer proof before native
Run/MCP activation, not an endurance campaign or a Classic-fault investigation.

## Preflight and prepared images

Gateway bridge `5B90037250`, expected MAC `10:bd:a3:df:5d:58`; ECU bridge
`5B90037242`, expected MAC `10:bd:a3:df:5c:f8`. Both current Mac endpoints were
present and an ownership check reported no owners. Recheck immediately before
physical action. Operator confirmation of the unchanged powered isolated pair,
Click wiring/termination/STB/common ground, analyser probes and absent actuators
was confirmed by the operator immediately before this run. These recorded
conditions are historical evidence, not permission for another run.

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

## Measured result — 2026-11-14

One run completed after the operator confirmed unchanged powered hardware.
Both MAC/chip checks matched; all bootloader, partition and application writes
verified. No additional flash, reset/retry or second telemetry burst followed.
Host source was `2eafe6e` (documentation-only on top of tested `9a8af37`); both
application hashes are exactly those listed above. Interrupt/task watchdogs
remained enabled. Both serial ports were free after normal source teardown.

| Boundary | Observed result | Limit |
| --- | --- | --- |
| ECU durable authorization | Protocol 2 `fd-telemetry-20-v1`, MAC `10bda3df5cf8`, sequence `2167961981`, value `677`; twenty exact payloads audited before PREP/GO | Synthetic fixture, no actuator |
| ECU controller | 20 reserved/admitted/completed/TX-done/TX-ok, zero reported error/close-error, final phase CLOSED and revoked | Not independent proof of electrical silence |
| Shared gateway owner | Ready, 20 admitted bus-capture FD64 frames, stream sequence 0..19, no first fault, confirmed Stop | One finite 5000 ms capture, software-intake clock |
| Actual saved archive | Strict reopen: 20 standard-ID `0x512`, FD+BRS/DLC15, all 1280 payload bytes match authorization, no omitted projection | Finite post-close archive, not continuous storage |
| Independent samples | 240000000 samples at 24 MHz, 10 seconds; 244797-byte compressed `.sr` | Digital transceiver-side observations, not analogue CAN levels |
| Wire payload comparison | All twenty payloads and ID/FD/DLC/BRS fields match the saved receipt; observed start intervals 100.0044..101.007 ms | Decoder CRC calculation is not implemented |

The archive is 8641 bytes; this run did not create a long raw capture.
Local evidence directory: `~/Documents/Cansim-evidence/c5-wire3-first-capture-20261114/`.
Original samples, ECU audit, host outputs, flash logs, source/image manifest,
original and experimental annotations, comparison script and raw pulse evidence
are retained locally under the corpus policy, not committed as large fixtures.

Important hashes:

- Original `.sr`: `aa28c7d886b824a65d401c8d25bf18e655017b4ac1caffccba74b895826dc454`.
- Receipt `.csrx`: `f558416340e968c48f99df480462cf9f1240b9797756334bb2cb0568ae707325`.
- ECU audit: `81252e449924d41120f5bd2d4223feedab00e47c8cbc1634756d295d5cca730d`.

### Offline decoder finding, preserved rather than suppressed

The original installed sigrok CAN decoder emitted one CRC-delimiter warning
and one NACK label on frame index 16. The strict original comparison therefore
failed, and its failure output remains preserved. There were no reported ECU or
gateway source faults. This was investigated offline without repeating hardware.

The decoder counts the FD CRC-21 region as 32 physical bits including its fixed
stuff bits, but still applies Classic dynamic destuffing early in that region.
For this frame it removes the bits at samples 144970490..501 and
144970550..561. Its delimiter label consequently moves two fast bits late.
The original raw channels independently show gateway TX low at
144970834..881 (48 samples, one nominal bit), received low at
144970836..883, while ECU TX remains recessive through that pulse. This is the
receiver-generated ACK which the original decoder labels as the delimiter;
its subsequent NACK label is already in the following recessive interval.

A separate **temporary offline decoder copy**, disabling Classic destuffing
after FD data, yields a recessive delimiter at 144970814..825 and ACK at
144970836..883. All twenty frames then have ACK labels and no decoder warning;
payload and ID/format annotations remain unchanged. The installed decoder and
firmware were not modified. This is a causal counterexample for that decoder
boundary, not a validated general CAN FD decoder repair. Its CRC validation is
still a stub: no independent CRC-validity claim is made.

The experimental comparison checks all twenty complete frames and original
archive facts. Seven negative controls reject wrong payload, FD flag, missing
frame, unconfirmed Stop, synthetic provenance, wrong order and wire-only payload
corruption. Keep the original warning and experimental result separately; do
not relabel the original decoder run as clean. A supported decoder correction
with broader FD CRC/stuff-boundary coverage is a separate tooling follow-up.

### Acceptance and remaining work

The finite ECU -> physical CAN FD -> C5 wire3 gateway -> shared host owner ->
archive/reopen byte-preservation claim is accepted for this single run. It is
not a soak, analogue/CRC qualification, product UI/MCP acceptance, application
TX gateway, or resolution of the historical Classic incident. No further
hardware action is needed to implement the next shared product integration.

Bounded independent evidence review: PASS, no P1/P2 overclaim found. Reviewer
inspected originals, experimental comparison and this receipt without rerunning
hardware. Documentation/diff checks pass. Repository executable code is unchanged
from the verified commissioning base, so no repeated unrelated core gate is
needed for this evidence-only integration.
