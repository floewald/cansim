# Historical foundation decision walkthrough

This records the original decision sequence, not today's open prerequisites.
Use [feature decisions](open-fundamental-decisions.md) and the
[capability map](../product/capability-and-decision-map.md) for current status.
The decision format below remains useful; do not reopen resolved choices solely
because their original question is listed here.


## Purpose

We will make consequential implementation decisions one at a time. Each stays
open for questions and discussion; it becomes an ADR only after an explicit
decision. This prevents an early convenience choice from silently becoming a
permanent architecture constraint.

## The format for every decision

1. **Bounded question** — what is being decided, and what is not.
2. **Evidence and unknowns** — known facts, assumptions, and missing input.
3. **Viable options** — advantages, disadvantages, risks, and later
   consequences.
4. **Provisional recommendation** — a reasoned lean, never a decision by
   default.
5. **Validation** — tests or a tracer bullet that would prove or challenge it.
6. **Revisit triggers** — facts that would justify changing the choice.
7. **Questions** — the questions to answer before moving on.

## Order

| Step | Topic | Why it comes here |
| --- | --- | --- |
| 0 | Evidence pass: real workflows/artifacts, expected workload, target OSs, ESP32 inventory. | Prevents decisions based on guesses. This is discovery, not an ADR. |
| 1 | V1 CAN capability boundary. | Establishes what the model must represent: Classic CAN only, FD-aware, or active CAN FD; multi-bus scope; explicit exclusions. |
| 1b | Protocol-family boundary: CAN and potential LIN. | Keeps shared concerns separate from incompatible bus semantics before defining CAN events. |
| 2 | Canonical CAN observation and adapter vocabulary. | F1b.2a now defines the implemented virtual slice. F1b.2b remains later physical adapter/capability vocabulary, rather than blocking the motor fixture. |
| 3 | Time, scheduling, and replay semantics. | F2a defines the implemented virtual clock and F2b.1 the deterministic scheduler; F2b.2 replay remains later and does not block the motor fixture. |
| 4 | Rust-core toolchain and local validation (decided as F6a). | Pins the portable Rust development/test workflow before the core scaffold; UI tooling stays deferred to F6b/T4 and hosted CI is optional. |
| 5 | Virtual motor core tracer bullet. | **Implemented:** deterministic CAN/FD motor core plus a thin local CLI; no recording, workspace format, automation, or hardware is implied. |
| 6 | Recording truth and performance envelope. | Defines reliable capture before recording/replay or file-format promises. |
| 7 | Workspace and simulation ownership. | Chooses Cansim configuration, schema/versioning, fixtures, and imported-artifact boundaries. |
| 8 | Safety and automation boundary. | Defines virtual automation first, then physical transmission controls. |
| 9 | Interchange profiles. | Specifies DBC/ASC support based on the earlier model and real samples. |
| 10 | Engine/UI deployment architecture. | Chooses process boundaries, storage approach, and validates Tauri/Electron with evidence. |
| 11 | Further tracer bullets and MVP slices. | Proves recording, UI, automation, and HIL assumptions after their corresponding decisions. |

Runtime data flow and source-code dependency direction are intentionally
different:

```text
source-code dependencies: UI → application → domain contracts ← adapters
runtime events: adapters / simulation → domain → recorder, application, UI
```

## Step 0 — evidence pass

Current known facts:

- The learning bench has two original-ESP32-class boards and SN65HVD230 CAN
  transceivers; it is a Classic-CAN-only physical bench.
- Work uses CAN FD, a K-Matrix/ARXML-related workflow, and frequent CAPL use.
- LIN may also be used; its role and hardware details remain to be discovered.
- The desired product starts simulator-first and may eventually complement or
  replace portions of a CANoe workflow.

Collect, without placing confidential company material in this repository:

- a capability list for typical work sessions (trace, recording, decoding,
  diagnostics, simulation, panels, test automation);
- a format/bus inventory (Classic CAN, CAN FD, LIN, DBC, ARXML, ASC, BLF,
  LDF, etc.);
- a workload profile (bus count, rough traffic volume, recording length);
- platform and interface expectations; and
- ESP32/transceiver/controller specifications.

## Step 1 — V1 CAN capability boundary (decided)

**Bounded question:** What must Cansim's first canonical model represent, and
what must the first implementation actively send/receive? This does not yet
choose a UI framework, file format, script language, or hardware adapter.

| Option | Advantages | Disadvantages and risks | Consequence |
| --- | --- | --- | --- |
| A. Classic-CAN-only model and implementation | Smallest learning path; exactly matches many ESP32 TWAI setups; smallest recorder/fixture scope. | CAN FD later changes payload, flags, validation, UI, and recording assumptions. | Fastest first build; potentially expensive migration. |
| B. FD-aware model; Classic CAN active first | ESP32 rig remains simple while domain types, recordings, and capabilities can represent FD; future adapters can reject unsupported modes clearly. | More up-front design and test cases; risks modelling features not used soon. | Keeps a clean route to CAN FD without promising it in v1. |
| C. Active Classic CAN and CAN FD from the first release | Earlier usefulness with modern real networks and FD logs. | Needs FD-capable adapters/test hardware and larger performance/compatibility scope; cannot be proved by a Classic-only ESP32 rig. | Delays the first end-to-end learning tool. |

**Decision:** Cansim will represent and actively support both Classic CAN and
CAN FD in its initial virtual workbench. Its core, simulator, trace, recording,
replay, and capability model must not treat FD as an afterthought.

The current ESP32 bench remains Classic CAN only. No claim of physically
validated CAN FD is made until suitable hardware exists. Virtual CAN FD is a
first-class software validation target; later physical CAN FD testing is a
separate hardware/HIL milestone.

**Validation before implementation:** examples in the contract must show
Classic standard and extended frames, CAN FD frames, and an explicit
`unsupported capability` result from a Classic-only adapter.

**Revisit triggers:** a real FD artifact/interface requirement that exposes a
missing model feature, or a hardware limitation that changes what a future
physical FD adapter can guarantee.

Step 1 is now closed. Step 1b has established the CAN/LIN protocol boundary.
F1b.1 has selected Classic data, Classic remote, and CAN FD data as the closed
v1 frame forms. [ADR 0007](../adr/0007-virtual-can-journal-and-logical-transport.md)
implements the deliberately narrow virtual observation/lifecycle slice,
[ADR 0008](../adr/0008-initial-discrete-virtual-time.md) implements its clock,
and [ADR 0009](../adr/0009-session-owned-virtual-scheduler.md) implements the
scheduler required for the motor fixture. The motor plant/ECU/scenario and
local CLI are implemented; physical adapter vocabulary remains later F1b.2b
work.

## Step 1b — protocol-family boundary (decided)

[ADR 0003](../adr/0003-protocol-family-boundary.md) records a narrow shared
session/clock/recording/audit coordination layer with separate CAN and future
LIN models and ports. It explicitly rejects a universal `Frame`, generic send
API, LIN placeholder implementation, or early protocol-plugin framework.

LIN remains a discovery candidate rather than an implementation commitment.
D5 is still required before a LIN simulator, LDF profile, adapter, or HIL lane
is proposed. The decision only prevents today’s CAN core from baking in a
misleading CAN-shaped future-LIN model.
