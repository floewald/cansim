# What we have, what is missing, and why

For the technical learning path—bits, payloads, ESP pins, code and architecture—
start with [From bits to Cansim](from-bits-to-cansim.md). This page is the
separate project-status explanation.

Status walkthrough: 2026-10-16. This explains the current bounded demo, not
every future CANoe-style feature. Exact resumption evidence belongs in
[current work](../plans/current-work.md); priorities belong in the
[backlog](../backlog.md). Hardware receipts are historical, never permission
to open or command a connected board.

## The bench in plain language

```text
Cansim on the laptop
    ↕ USB serial / UART
Gateway ESP + CAN transceiver
    ↕ physical CAN bus
ECU ESP + CAN transceiver
    → optional servo output (currently deferred)
```

The **gateway** is the laptop's adapter, not the ECU under test. The **ECU**
runs our motor example and publishes status. The current plant position is
fixture/model state: adding a hobby servo would show movement, but its three
wires do not return measured shaft position to Cansim. The logic analyser is
an independent observer of selected digital pins, not the laptop's CAN adapter.

Without the servo we can still prove a useful demo: send a target over CAN,
observe the ECU's reported position, display the received messages and save/
reopen the run. Physical movement is a separate optional demonstration.

## Five things that must not be confused

| Evidence | What it tells us | What it does not tell us |
| --- | --- | --- |
| Analyser decodes a CAN frame | Bits with that frame structure reached the probed logic-level signal. | Cansim received, decoded or saved it; electrical margins are good. |
| Laptop write accepted | The local transport accepted the command bytes. | Gateway/controller/ECU accepted them. |
| Matching controller result | The gateway reports an outcome for that specific request/TX identity. | Motor movement or application-level ECU acknowledgement. |
| Later ECU status | The ECU reported a value after the command. | Causality when status has no command ID, or measured servo shaft position. |
| Recording reopens correctly | The saved verified prefix contains the retained facts. | Every bus frame was captured, or that old permissions are valid now. |

This distinction is why a nice waveform is valuable, but is not by itself the
complete tool → command → ECU → saved recording demonstration.

## Implemented components versus connected paths

| Area | Available now | Still missing from the combined demo |
| --- | --- | --- |
| Virtual motor and charts | Deterministic motor fixture, decoded signals, chart/navigation and latest-message components. | Bind the current physical session to the intended native workspace; UI design remains open. |
| Physical receive | Explicit v2 capture lifecycle, one background reader, finite storage worker, CLI recording/reopen and bounded offline pages. | Fresh native walkthrough and broader recovery/load evidence. |
| Physical evidence | A five-second RX-v2 HIL run saved/reopened 61 real frames in 465 records with clean Stop. | This receive-only run did not exercise v2 control. |
| Command protocol | Versioned guarded payloads, portable C runtime, host correlator and fixed one-cycle owner tested with actual C-produced bytes; separate guarded ESP profile and passive-view background worker software tests. | Explicit host deployment/setup and native binding, optional full-trace attachment; fresh physical acceptance. |
| Required command audit | Finite companion writer/reader, asynchronous worker and software owner with exact persistence receipts and post-wait policy checks. | Live/native attachment and hardware evidence; not indefinite storage. |
| Servo example | Default-disabled PWM/mapping software. | Verified supply/pinout/GPIO configuration and separately authorized movement test. Not needed for the first combined demo. |

**Important:** the gateway's last verified deployed profile is receive-only v2.
The old native H2 control screen uses v1. Earlier v1 guarded HIL demonstrated
the narrow command loop, but does not make the new v2 combined path ready.
Do not interpret existing Arm buttons as proof that this migration is finished.
The [demo checkpoint](../plans/demo-delivery-checkpoint.md) owns that boundary.

## Why the current software work matters

Full **traffic recording** is optional. Required **command audit** is the
compact evidence of what we asked hardware to do and what happened next. It
must not disappear when an operator stops an optional trace.

The new worker moves audit disk operations off the caller's status lock. It
distinguishes “queued” from “actually written, read back and synced.” A storage
fault stays visible; a late successful write cannot silently make control
healthy again. These checks are tested with real local files and synthetic
C-produced protocol evidence, not fresh hardware traffic.

The new fixed owner keeps receiving while an intent is being saved, then checks
the current connection, fault state, expiry and permission **again** before
sending. This is tested with scripted transport and real files, not fresh
hardware control. Conditions can change during a slow disk operation. A saved intent
alone is not permission. Arm grants narrowly scoped permission; Disarm removes
it. Neither is a physical motor-stop guarantee.

## Remaining route, without adding more to the demo

1. The fixed one-cycle owner now joins audit, pending intent and revalidation
   in software, including fault/cancel/expiry during delayed storage. Bind it
   to an explicitly matched guarded deployment/adapter next.
2. Bind matching guarded firmware and native controls; reuse existing monitor,
   chart and recording components rather than build a second reader/engine.
3. Perform a freshly authorized bounded HIL run: Arm → target → controller
   result → later ECU status → Disarm, then independently reopen the evidence.
   Any newly observed fault gets a regression before another authorized attempt.
4. Optionally connect/verify the servo after its separate power/wiring preflight.

Long-running recordings, generic transmit, dockable UI refinement, panel/
rest-bus authoring, CAN FD hardware and LIN remain later milestones. They are
important product work, but not prerequisites for this small combined example.
Use the roadmap's [effort envelope](../plans/demo-delivery-checkpoint.md#next-work-and-effort-envelope)
as planning guidance, not a promise based on how many “go on” messages we send.
