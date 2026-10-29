# Virtual LIN schedule tracer

Branch `codex/virtual-lin-tracer` from synchronized main `1f25910` (PR127).
The user selected virtual LIN after the ARXML and multi-ECU CAN checkpoints,
while hardware and colleague feedback are unavailable.

## Outcome

Offer a small, visible and API-accessible standalone virtual LIN demonstration:
one controller schedules a repeated unconditional signal-frame header; one
responder sends bounded data with enhanced checksum. A finite report shows the
controller's original header and the responder's original response as distinct,
ordered LIN facts with session-relative virtual time, participant identity and
their relationship. The example is owned Cansim data, not an imported LDF or
representative corporate matrix. Use the existing virtual clock value but give
this LIN-only session its own clock; no CAN/LIN synchronization is implied.

The protocol model is separate from CAN: six-bit signal-frame IDs, protected
identifier parity, bounded 1–8-byte responses and enhanced checksum. Validate
unsupported diagnostic/reserved IDs, invalid parity, malformed/empty payloads,
backward advance, overflow and execution bounds rather than silently inventing
behavior. A header's break/sync are logical components, with no claimed wire
duration; the ordered header/response at the same virtual instant is a logical
model, not a physical timing claim. No LDF, diagnostic frame, classic checksum
support, hardware, fault simulation, recording, cross-protocol routing or
general project/editor is included. Do not flatten LIN into CAN frames.

Protocol reference: [LIN Consortium specification 2.2A, sections 2.3–2.4 and
2.8](https://community.nxp.com/pwmxy87654/attachments/pwmxy87654/16-bit/18786/3/LIN_Specification_Package_2.2A.pdf).
The narrow example and no-wire-time behavior are Cansim profile choices, not a
claim of full LIN 2.2A conformance.

## Acceptance and AI/API impact

Deep lane and red-first. Test identifier parity against independent published
vectors, corruption and invalid ranges; test enhanced checksum including a
carry example and one/eight-byte bounds. Test scheduled header then response,
exact clock/sequence/participant and raw data, direct vs incremental advances,
the nearest unscheduled instant, backwards/too-large requests and deterministic
repeat. The finite example must have an explicit bounded duration/event count
and no wall-clock sleep. UI and structured MCP invoke the same application
operation, label isolated ownership, disclose limits, preserve the active CAN
workspace and use explicit virtual-control permission; test denial/revocation,
consumer composition and meaningful error paths. Document any bounded API gap.

One targeted independent review covers protocol semantics, event/source
identity, timing, bounds and authority. Focused checks precede one core gate
and the changed native/frontend gates with the Python virtual environment.
Actual hardware and mixed-protocol coordination remain separate work.

## Checkpoint

The new protocol module has red-first identifier, parity, checksum, bounds and
clock tests, including published reference values. It produces five typed
header/response pairs with one standalone virtual clock. Application and
attached-MCP composition tests exercise the same report, denial, revocation
and an unchanged CAN owner. The desktop uses the same projection; its native
test checks the producer-generated fixture consumed by the component test.

The independent review passed protocol semantics, ordering, provenance,
permission and the stated limitations against the linked specification. A
subsequent small report change adds explicit network identity, with its own
red-first application/API assertion and refreshed producer fixture; the same
reviewer passed that change. Final software-gate evidence is recorded below.

| Acceptance / boundary | Focused evidence and near miss | Still unproven |
| --- | --- | --- |
| Typed LIN semantics | `cansim-lin` contract tests use independent ID/parity and checksum vectors; malformed parity, ID and payload lengths refuse | Full LIN conformance or wire behavior |
| Deterministic schedule | Five ordered header/response pairs, linked source, exact timestamps, split vs direct advance, time-limit/backwards refusal | A shared CAN/LIN clock, physical timing or faults |
| Application → desktop/MCP | Native-generated fixture consumed by component; shared bridge result, denial/revocation and unchanged CAN owner | LDF/project editing, recording, other platforms or user acceptance |

AI/API impact: **covered for the bounded example**. Both surfaces call one
application operation and use one projection; `cansim_virtual_lin_demo` is
discoverable to an explicitly authorized virtual-control client. Arbitrary LIN
configuration, LDF authoring/import, a shared session and recording have no
UI/API support and remain under L5/M4. No virtual control grants hardware
authority.

## Core-gate diagnosis — synthetic guarded audit test

At `8f65748`, frontend and native gates passed. The core gate failed in an
existing synthetic guarded-background test: an admitted action was refused
because its selection changed before staging. The original receipt is
`target/cansim/validation/1793315046878606000-29235-0/receipt.tsv`; its log
does not identify which action or control-state transition occurred.

With temporary test-only diagnostic output and the same simulated peer, a
repeat reproduced refusal of Target after an injected audit failure changed
the selection. The rejected sink entry was the earlier Arm `GatewayEvidence`,
not the intended next Target intent (`/tmp/cansim-lin-guard-entry.log`). This
demonstrates a possible race in the test's unrestricted fault injection, not
the exact cause of the original failure. The production selection guard is
unchanged. The test sink now fails only a later intent after Arm; a red-first
near miss shows an earlier observation is accepted, and the real audit reader
asserts the Arm evidence survived before the Target intent failure. Focused
tests pass, including 20 synthetic repeats; no physical control was attempted.
Independent review passed the test-only repair. The focused guarded-background
group passed all 27 tests. The final core gate passed at `93cda68`, receipt
`target/cansim/validation/1793315393282342000-33686-0/receipt.tsv`. Native and
frontend gates passed at `8f65748`, receipts
`target/cansim/validation/1793315046878604000-29237-0/receipt.tsv` and
`target/cansim/validation/1793315046878635000-29236-0/receipt.tsv`; the later
changes affect test infrastructure and documentation only. The separate macOS
review build succeeded, but the Mac locked before its visual walkthrough. The
producer-backed component test and native command test pass; they are not a
claim of native visual rendering or user acceptance.
