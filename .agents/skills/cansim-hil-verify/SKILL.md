---
name: cansim-hil-verify
description: Prepare, assess, or perform Cansim hardware-in-the-loop verification, ESP firmware build/flash, physical CAN capture/control, fault-bench runs, or actuator/debugger preflight. Select even when hardware is unavailable to separate software evidence from pending HIL. Selection does not authorize hardware mutation. Not needed for purely virtual delivery.
---

# Verify one named physical claim

Read root `AGENTS.md`, the complete
[safety contract](../../../docs/safety/physical-bus-and-automation.md), and the
[HIL entry point](../../../hil/README.md). Select and read the actual profile's
procedure/plan; H0 ping/pong commands are not a substitute for an H2 or fault
procedure. For an incident, also use `cansim-diagnose`.

1. Define one observable claim, bounds, expected evidence and non-claims.
   Inspect current source, role configuration and tooling. USB descriptors or
   port names alone do not establish firmware identity or CAN readiness.
2. If hardware or current operator confirmation is unavailable, perform only
   in-scope software checks/preparation. Leave HIL pending with the exact missing
   confirmation. Never infer permission from the current-work handoff.
3. Before each physical mutation, confirm the current isolated target,
   role/port, wiring/termination/shared ground, actuator-power state and serial
   ownership. Do not terminate another owner. Build, flash, serial open/reset,
   capability-only intake and CAN control are different actions: use only the
   explicitly authorized procedure. Inspect source-bound manifests/image
   identities before flashing; never silently substitute or rebuild an image.
4. Physical transmit still requires explicit target/bitrate/arming and audit.
   Preserve authority/loss faults; stop on unexpected controller, wiring or
   safety-state failures. Follow only documented bounded capability retries,
   not reset/control retries until a pass. A lost link or Disarm does not prove
   actuator outputs stopped.
5. Retain a bounded run record under the selected procedure and
   [corpus policy](../../../docs/engineering/trace-corpus-policy.md). Record
   revision/profile, actual image/role identity, topology, observed evidence,
   restoration state and unresolved items. Restore only within the approved
   procedure; report an incomplete restoration, never assume it succeeded.

Report software checks separately from measured HIL acceptance. Distinguish
CAN controller success, ECU response and measured physical motion; none
automatically proves the others. State untested profiles, load and protocols.
