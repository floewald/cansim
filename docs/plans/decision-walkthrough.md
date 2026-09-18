# Decision walkthrough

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
| 2 | Canonical frame and event vocabulary. | Defines what simulator, recorder, UI, and adapters can exchange. Depends on step 1. |
| 3 | Time, scheduling, and replay semantics. | A timestamp means nothing until clock and ordering rules are chosen. |
| 4 | Recording truth and performance envelope. | Defines reliable capture before UI or file-format promises. |
| 5 | Workspace and simulation ownership. | Chooses Cansim configuration, schema/versioning, fixtures, and imported-artifact boundaries. |
| 6 | Safety and automation boundary. | Defines virtual automation first, then physical transmission controls. |
| 7 | Interchange profiles. | Specifies DBC/ASC support based on the earlier model and real samples. |
| 8 | Engine/UI deployment architecture. | Chooses process boundaries, storage approach, and validates Tauri/Electron with evidence. |
| 9 | Toolchain and CI specifics. | Pins the supported development environment before the scaffold. |
| 10 | Tracer bullets and MVP slices. | Proves the risky assumptions in the agreed architecture. |

Runtime data flow and source-code dependency direction are intentionally
different:

```text
source-code dependencies: UI → application → domain contracts ← adapters
runtime events: adapters / simulation → domain → recorder, application, UI
```

## Step 0 — evidence pass

Current known facts:

- The learning bench has two ESP32 boards and CAN transceivers; exact models
  are not yet recorded.
- Work may involve ARXML; DBC/ASC/BLF/CAN FD/UDS/CAPL usage is not yet known.
- The desired product starts simulator-first and may eventually complement or
  replace portions of a CANoe workflow.

Collect, without placing confidential company material in this repository:

- a capability list for typical work sessions (trace, recording, decoding,
  diagnostics, simulation, panels, test automation);
- a format/bus inventory (Classic CAN, CAN FD, DBC, ARXML, ASC, BLF, etc.);
- a workload profile (bus count, rough traffic volume, recording length);
- platform and interface expectations; and
- ESP32/transceiver/controller specifications.

## Step 1 — V1 CAN capability boundary (open)

**Bounded question:** What must Cansim's first canonical model represent, and
what must the first implementation actively send/receive? This does not yet
choose a UI framework, file format, script language, or hardware adapter.

| Option | Advantages | Disadvantages and risks | Consequence |
| --- | --- | --- | --- |
| A. Classic-CAN-only model and implementation | Smallest learning path; exactly matches many ESP32 TWAI setups; smallest recorder/fixture scope. | CAN FD later changes payload, flags, validation, UI, and recording assumptions. | Fastest first build; potentially expensive migration. |
| B. FD-aware model; Classic CAN active first | ESP32 rig remains simple while domain types, recordings, and capabilities can represent FD; future adapters can reject unsupported modes clearly. | More up-front design and test cases; risks modelling features not used soon. | Keeps a clean route to CAN FD without promising it in v1. |
| C. Active Classic CAN and CAN FD from the first release | Earlier usefulness with modern real networks and FD logs. | Needs FD-capable adapters/test hardware and larger performance/compatibility scope; cannot be proved by a Classic-only ESP32 rig. | Delays the first end-to-end learning tool. |

**Provisional lean:** B, *only if* the extra model remains small and the
evidence pass suggests CAN FD is plausible in the intended work environment.
Otherwise A is the honest smaller start. C needs concrete FD hardware and use
cases, not aspiration alone.

**Validation before implementation:** examples in the contract must show
Classic standard and extended frames, and—if B or C is selected—FD frames and
an explicit `unsupported capability` result from a Classic-only adapter.

**Revisit triggers:** a real FD artifact/interface requirement, a confirmed
Classic-only target for the foreseeable future, or ESP32/controller constraints
that affect even passive FD handling.

**Questions to settle step 1:**

1. Is CAN FD already common or expected in the work environment?
2. Is first value a learning tool for the ESP32 Classic-CAN bench, or must it
   soon inspect real FD recordings/networks?
3. Do we want to support only one bus in the first virtual fixture, or make
   multi-bus/session topology part of the initial model?
4. Are standard and extended identifiers both important to your learning/work
   use cases?

We do not advance to Step 2 until the Step 1 boundary is explicitly chosen.
