# Virtual workbench foundation

## Outcome

Turn the existing virtual motor tracer into the first Cansim **project
workbench**. It must make a simple virtual setup understandable before it
attempts generic physical transmission, general rest-bus simulation, or a
panel/scripting system.

The initial project is intentionally fixed and local: one virtual 500 kbit/s
Classic-CAN bus, a controller, the simulated `motor-target-v1` ECU, the
included DBC definition, and the existing deterministic scenario. It is a
real application projection of the current engine, not a second simulation or
a UI-only mock.

## Decisions to make before implementation

1. **Project model and persistence:** decide the smallest Cansim-owned project
   manifest, its version/migration rules, and how it references imported DBC
   material without copying Vector project semantics. This closes the first
   useful part of F4.
2. **Information architecture:** decide the stable top-level navigation:
   `Network`, `Trace`, `Graphics`, `Panels`, and `Recordings`, with physical
   work clearly separate from the default virtual workspace.
3. **Topology meaning:** decide which node facts are canonical in v0: name,
   type (`simulated`, `physical`, `passive`), attached bus, run state, and
   source/provenance. A topology view must project this model; it must not
   invent connectivity based on observed frames.
4. **Trace interaction:** one selected raw event must link trace row, decoded
   signals, graphics cursor, and inspector. Signal views remain projections;
   raw evidence and health/loss facts stay visible.

## First layout

```text
project/navigation       main work area                         inspector
------------------       ------------------------------         ---------
Buses                    Network | Trace | Graphics             selected node,
Nodes                    Panels | Recordings                    frame, signal,
Definitions                                                        health/provenance
Scenarios

bottom strip: session state · virtual time · recording health · transport/loss facts
```

The first release need not implement docking or saved user layouts. Fixed,
resizable regions are sufficient if the selected object and its source are
always obvious.

## Deliberate non-goals

- No arbitrary CAN sender, cyclic hardware TX, or hardware auto-discovery.
- No ARXML import, Vector `.cfg` compatibility, replay-as-simulation, or a
  general scripting runtime.
- No general panel designer yet. The guarded motor control remains a
  fixture-specific HIL panel that later lives inside the workbench.
- No claim that a topology diagram proves ECU behaviour, electrical wiring, or
  physical source completeness.

## Incremental delivery order

1. **W1 — project read model:** an application-owned fixed virtual project
   projection, including bus/nodes/definition/scenario metadata and source
   labels. No persistence or UI layout yet.
2. **W2 — workbench shell:** render navigation, topology, trace, inspector,
   and bottom health strip from W1. Reuse the deterministic motor fixture.
3. **W3 — linked trace views:** synchronize selected raw fact, decoded signal,
   graphic cursor, and health/loss explanation through stable journal identity.
4. **W4 — controlled virtual actions:** introduce named-message/signal intent
   and one-off/cyclic virtual send through application policy. This is the
   precursor to, not an implementation of, generic physical TX.
5. **W5 — declarative rest-bus nodes:** periodic publications and
   receive-triggered rules run on virtual time and are recorded as ordinary
   evidence. Complex scripting and general panels remain later lanes.

## Evidence matrix

| Acceptance claim | Smallest evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Workbench data comes from application/domain state, not duplicated UI simulation. | W1 application test plus W2 backend DTO test. | Unknown node/definition identity is rejected, not silently substituted. | Persistent user projects and imported artifact migration. |
| The selected raw trace fact remains the anchor for signal/graph/inspector projections. | W3 deterministic fixture test and focused desktop test. | Loss/health facts never pretend to be frame/signal values. | Representative live/high-rate rendering. |
| Virtual actions do not grant physical transmit capability. | W4 policy test and command-surface inspection. | A physical adapter/source token is rejected by virtual actions. | Generic physical TX and adapter capability negotiation. |
| Simulation remains deterministic. | W5 repeat-run virtual-time test. | Same-time node work has stable explicit ordering. | CAN arbitration/wire timing or physical ECU fidelity. |

## HIL relationship

The H2 motor tracer remains a separate, opt-in hardware proof. Its successful
Arm → target → status → Disarm evidence will populate a future guarded HIL
panel; it must not determine the workbench's ordinary navigation, simulation,
or project model.
