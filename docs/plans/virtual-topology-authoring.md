# Virtual topology authoring — decision checkpoint

Branch `codex/virtual-topology-authoring`, from synchronized main `a3a8226`
(PR114 merged). The user requests a small editable virtual Bench topology,
shared UI/API behavior, and a strategy/backlog discussion afterward. The user prefers investing in a broader architecture for multiple ECUs and
CAN/CAN FD/LIN networks. The [architecture discussion draft](multi-network-workspace-architecture.md)
identifies the current foundations, proposed boundaries and open choices. It is
not an accepted schema or permission to operate hardware.

## Current facts

- Bench's controller → CAN → motor diagram is currently a fixed presentation.
  The version1–3 motor workspace definition contains actions, panel and optional
  cyclic command, but no persisted participant or connection graph.
- The target motor scenario creates one bus and registers both fixed actors on
  it. It uses one deterministic virtual scheduler and a canonical journal.
  A disconnected participant must therefore change real delivery/publication,
  not only the drawing; status and recording provenance must remain truthful.
- MCP already accepts complete inert workspace JSON for validation/open, with
  revision and ownership guards. It does not provide a general topology
  authoring or persistence service. UI-only editing would leave an AI/API gap.

## Decision options

1. **Bounded executable tracer:** persist and validate one virtual CAN bus and
   the controller/motor connection, allow connection changes before a fresh run,
   and demonstrate that disconnecting changes actual command/status delivery.
   Use the same application contract for desktop and structured clients; reject
   unsupported graphs instead of pretending they execute. Keep existing v1–3
   workspaces compatible. This proves a narrow end-to-end behavior while leaving
   a general project graph, other protocols and editing during a run undecided.
2. **General model first:** agree a project manifest, typed buses/participants,
   bindings and identity/lifecycle rules before implementing topology editing.
   This can better inform future multi-bus and mixed-protocol work, but delays
   the small executable tracer and requires more product/architecture decisions.

For either route, specify how a workspace is saved/reopened, versioned and
validated, what happens to an active session and its evidence when a draft is
edited, and how UI and API perform equivalent operations. Imported artifacts
remain separate from Cansim-owned configuration. No physical authority, serial
access, arbitrary frame sender, or new scheduler follows from this choice.

## Resume

Discuss the draft and agree the relevant boundaries; then reconcile current Git
and PR state, write a bounded acceptance plan including an AI/API impact check,
and use red-first behavior and producer/consumer tests. Independent review and the risk-appropriate final
software gates precede any integration. Use a Python virtual environment for
tests. The original checkout's HIL edits and the separate Rust experiment must
remain untouched. After implementation, discuss strategy, architectural choices
and backlog priorities with the user; UI layout is a separate discussion.
