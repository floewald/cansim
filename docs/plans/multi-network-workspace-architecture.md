# Multi-network workspace — architecture discussion draft

Status: **proposal for discussion**, not an accepted ADR, schema or implemented
feature. The user wants flexible setups with multiple ECUs and different
protocols, including Classic CAN, CAN FD and LIN. UI layout is a separate
subject. A small tracer should prove the general boundaries, not define the
product as one hard-coded motor topology.

## What exists and what is missing

The core `VirtualCanSession` already supports multiple CAN endpoints and multiple
receivers under one virtual clock and journal. Its CAN transport is logical:
it does not model wire duration, arbitration or physical ACK. The scheduler is
currently owned by the CAN-specific session, and individual fixture code handles
its wake-ups. Sharing that coordination with a future LIN runtime requires an
explicit boundary change; it does not exist today. The present
motor-target scenario creates its own fixed bus and actors; the editable
workspace document describes that motor fixture, not a general multi-ECU
project. Durable recording, AI jobs and desktop views are useful but remain
scoped to existing profiles and owners. None of these constitutes general
mixed-protocol project execution.

[ADR 0003](../adr/0003-protocol-family-boundary.md) already separates CAN and
future LIN behavior while sharing narrow session coordination. LIN is not yet
implemented. The proposal below extends that direction to project structure; it
does not silently introduce a generic protocol frame or claim LIN support.

## User-facing model

A project describes a test setup the user can save, validate and reopen. A
session is one execution of a particular validated project revision. A project
can describe multiple networks and participants; a participant can have multiple
protocol-specific ports. A connection joins a compatible port to one network.
For example, a gateway participant might have one CAN port and one LIN port,
with separate networks; forwarding between them is explicit gateway behavior,
not an automatic consequence of drawing both connections.

A participant could represent a simulated ECU, an external/physical ECU, a
host tool or gateway. Its identity, network ports and role are distinct from a
behavior model or message-definition artifact bound to it. A device or adapter
may expose several channels; mapping a configured connection to actual hardware
is an explicit, capability-checked binding, not a property that grants authority.
This is a conceptual model: exact terminology and serialization remain open.

```text
Project revision
  Network CAN-A ─ Controller CAN port
                ├ Motor ECU CAN port
                └ Gateway CAN port
  Network LIN-A ─ Gateway LIN port ─ LIN participant port

Execution session = validated project revision + selected runtime bindings
```

CAN Classic and CAN FD are related frame capabilities/configuration within the
CAN family; whether a channel and its participants can use a given form requires
explicit supported configuration/capability checks. LIN has its own schedule,
header, response and checksum semantics. A project *describing* a LIN network
must not be presented as proof that Cansim can validate, simulate, record or
connect it today. This sketch does not specify a placeholder LIN schema.

## Proposed boundaries to evaluate

- **Project definition:** owned configuration, stable identities, network and
  port relationships, behavior bindings and references to imported definitions.
  Preserve imported DBC/LDF/other artifacts separately from Cansim-owned edits.
  Decide document layout, schema versions, migrations and validation separately.
- **Protocol modules:** each family owns its own configuration, frame/event
  semantics, transport and validation. Shared services coordinate identity,
  lifecycle, clocks and provenance; they do not flatten protocol data.
- **Simulation composition:** a session constructs supported virtual networks,
  behavior instances and their port bindings from a validated snapshot. The
  current motor scenario is a fixture to adapt at a deliberate seam, not the
  project model. No second clock or UI-driven timers.
- **Execution and evidence:** a running session retains its configuration
  identity independently of later draft edits. Facts and decoded projections
  retain network/participant/source provenance. The existing recording format
  does not yet promise the project snapshot or mixed-protocol evidence; those
  need their own explicit contracts and migration/compatibility work.
- **Hardware and authority:** selected device/channel binding, capabilities,
  clock domain, preflight, ownership, audit and permission are explicit and
  protocol-specific. A project, AI client or virtual simulation cannot arm or
  transmit on hardware merely because a physical participant is described.
- **Application/API:** the desktop, scripts and AI clients use the same
  operations for discovery, project validation, supported editing, snapshots,
  execution and evidence. UI gesture/layout is a projection, not another source
  of topology or simulation truth. Bounds and errors must be documented.

## First executable tracer to assess

Use a Cansim-owned virtual-only example with **two CAN networks and multiple
participants**, where at least one participant is connected to each network.
Run explicit traffic on both, check that it stays on the correct bus and that
multiple receivers do not duplicate a canonical observation. Round-trip a
versioned project through the same application validation used by UI/API,
start an immutable session snapshot, and show that edits or invalid references
cannot silently change an active session. Exercise Classic and FD frame forms
only where the selected virtual capabilities permit them; do not claim wire
arbitration or physical FD proof. Adapt a real existing behavior at the
composition boundary, or clearly identify a narrower first checkpoint if that
requires further implementation work.

This tracer is deliberately richer than the one-motor toggle but still does
not implement LIN. A separately specified LIN tracer should exercise actual
header/schedule/response behavior and prove that the shared boundaries are not
CAN-shaped before claiming mixed-protocol execution. Multi-protocol routing,
LDF import and physical interfaces each need their own scoped acceptance.

## Decisions for discussion before treating this as a contract

1. What is the minimal user-visible project and how are project documents,
   imported artifacts, layout and run recordings organized and versioned?
2. How do logical ECU/participant identity, model instances, ports and device
   channels relate, including one ECU with several ports and gateway behavior?
3. Which configuration is frozen at Start, what edits are allowed while running,
   and how is the exact configuration associated with a recording?
4. Which validation states distinguish a valid design, an unsupported protocol,
   an incomplete binding and an executable virtual or physical setup?
5. Which virtual timing, ordering and fidelity claims are necessary for the
   first multi-ECU use case? How will separate physical clocks be represented?
6. What is the first useful LIN workflow and minimal contract, and what would
   demonstrate interaction with a CAN network without flattening either?
7. What project/API operations and permission scopes are required for humans,
   scripts and AI, including creation, validation, revision and persistence?

The direction should guide small independently verifiable implementation
slices. Do not introduce a general plugin system, arbitrary protocol registry,
full CANoe compatibility or physical operation simply because the model makes
room for them.

## Selected delivery — 2026-10-29

The user approves this direction. Start with a bounded, versioned **virtual CAN
project definition and shared validation** checkpoint, then compose a finite
multi-network run in a following checkpoint. The first contract represents
project/revision, named networks, participant identities, typed CAN ports and
explicit port-to-network connections. Only supported virtual CAN declarations
are accepted; an unknown protocol, physical binding, unknown field/version,
dangling reference, duplicate identity or incompatible/double port binding is
refused before execution. CAN FD permission is explicit per virtual network;
physical bit timing is not inferred. Keep v1–3 motor definitions unchanged.

The initial project document is bounded inert data, and is not itself an owner,
permission, running session, recording snapshot or general project manager.
Round-trip uses the local adapter; validation is application-owned. A structured
read-only AI operation exposes the same validation and a concrete example, so
this checkpoint does not require GUI clicking. A desktop editor, project file
persistence UX, editable shared owner/revisions and run lifecycle remain open
and must use the same contract when implemented. This is a named incremental
AI/API coverage boundary, not a claim of full authoring parity.

Deep lane: red-first application and parser tests including cross-network and
identity near misses, real parser→application and API→application composition,
one named review of protocol/identity/authority and one final appropriate gate.
The later execution checkpoint must copy the validated revision, construct actual
virtual buses and receivers, demonstrate isolation, exactly one observed fact
per emission with multiple receivers, and expose equivalent structured results.
No LIN implementation, physical access, generic plugin mechanism or hardware
acceptance is implied by either checkpoint.

### Definition checkpoint evidence

Application tests reject duplicate or missing references, duplicate connections,
unconnected ports, wrong version and zero revision. The strict local adapter
round-trips a two-network example and a maximum-sized valid project, rejects
LIN/physical/unknown/duplicate fields and noncanonical revision strings, and
keeps the canonical example within the existing MCP request bound. The real
standalone and attached read-only MCP paths validate the same document without
changing the active owner; revocation still refuses access. Existing motor
workspace behavior is separate. Revision is an authored decimal-string label,
not yet a guarded server revision or evidence of a saved run.

The named independent review passed identity, protocol/authority separation and
bounds, but found that the original AI validation tool did not expose its input
shape. The published tool schema now includes the actual complete example;
the contract test discovers that example and validates it, and the reviewer
closed the finding. No physical access or LIN simulation was performed.

The first broad gates did not pass. The native attached-MCP test reported a
desktop request read error during attachment; its focused repeat passed, but
the underlying I/O cause is unknown. The core gate later found an existing
catalog-test temporary directory already present. A deterministic same-clock
test reproduced identical generated names; a test-only counter now guarantees
distinct names within one process, and the catalog test group passes. The
original collision's exact cause is not proved. Failed receipts remain under
`target/cansim/validation/1793296334381569000-46813-0/receipt.tsv` and
`target/cansim/validation/1793296334381564000-46812-0/receipt.tsv`.

After the test-only correction, the core gate passed in
`target/cansim/validation/1793296769344294000-49286-0/receipt.tsv`; the native
tests and strict lint passed separately in
`target/cansim/validation/1793296700817670000-49035-0/receipt.tsv`. Python
subprocesses used the dedicated virtual environment. The independent reviewer
also passed the same-clock test isolation repair, without claiming a proven
root cause for the original collision.
