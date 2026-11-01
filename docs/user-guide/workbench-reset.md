# Fresh workbench trial

This is the separate `codex/workbench-reset` entry: **Bench → Run** over
the existing Rust owners. It does not replace the ordinary Cansim entry. The
complete first profile sends a target when a panel button is operated. The ECU
continues toward that target and publishes status; repeated target requests are
not required. “Rest-bus controller” means Cansim supplies that missing controller
behavior, not that every command must be periodic.

## Launch

Use the repository's Node 24.21.0 / npm 11.19.0 reference toolchain and existing
Rust/Tauri prerequisites, from this worktree:

```sh
cd apps/cansim-desktop
npm ci
npm run tauri -- dev --config tauri.reset.conf.json
```

The window is **Cansim · Fresh workbench**, on port 1424 with a separate app
identifier. A browser URL alone has no native backend. Each native process owns
its own run; this window does not attach to another running Cansim instance.

## Create a bench and panel

1. In **Bench**, name the project and CAN network in Properties. The canvas shows
   the PC/controller, gateway and motor ECU. Drag a node to arrange it, or focus
   it and use arrow keys. **Arrange** restores the initial positions.
2. **Add gateway** opens Interface → Channel → Review. Select or type the
   gateway serial endpoint. **List connected interfaces** lists candidates
   without opening them. This profile supports ESP32 guarded v2, Classic CAN,
   channel 0 at 500 kbit/s. Adding it stores intent only; no connect, flash,
   reset, Arm or traffic is performed. A gateway is an adapter, not the ECU.
3. In **Run → Edit panel**, use the motor example or add buttons, values and status
   indicators, up to 16 controls. Select a control to edit its label and named
   action/signal. Drag to reorder or use the up/down buttons. Edit the two target
   presets; powered servo operation requires 400–600 ticks. Neutral 500 and
   Arm/Disarm belong to Run and cannot be removed by the panel editor. **Done
   editing** returns to the control panel, chart and node values together.
4. **Save project** creates a new version on this computer. **Project → Open
   project** reopens a selected version. The active run uses a frozen copy;
   the UI pauses editing while it is active. Opening/saving does not run it.

The saved version contains the bench, gateway binding, widget order/bindings
and canvas positions. It never contains an Arm grant, preflight confirmations,
serial handles or a live run. Versions are in the app-local `servo-workbenches`
folder, with at most 128 saved versions in this trial. Existing files are never
overwritten. An invalid/incomplete file is reported instead of silently skipped.

The top **Project** menu is available from either workspace: New from motor
example, Open, Save version, Configuration source and Settings. Bench and Run
are working areas, not substitutes for file/project operations.

## Show the Python configuration

Choose **Project → Configuration source**. **Setup · Python** displays the
current draft's action presets, ECU status period and optional virtual rest-bus
cycle as `config/workspace.py`. **Panel · Python** displays its actual labels,
order and bindings as `panels/main.py`. The two files use the existing
[Python generator](python-panel-quickstart.md), and can be selected/copied into
an editor. Generation is explicit trusted local Python execution; the viewer
does not execute it. **Bench · JSON** shows the complete draft, including its
gateway binding and topology positions.

These are generated representations of the current draft, not original source
files or the immutable definition of an earlier run. Python currently describes
the bounded motor behavior and panel; topology/hardware are still in bench JSON.
Importing an edited Python project into this fresh entry is not implemented.
There is no arbitrary diagnostic behavior or physical periodic sender here.

## Rehearse virtually

1. Go to **Run**, leaving **Virtual** selected. **Start** loads this project's
   validated panel and begins a recording. A physical gateway is not required.
2. Choose a named target on the panel. **Step · 100 ms** advances the virtual
   clock. In **Nodes**, expand a participant with **+**, then its message, to see
   signals updating in place. Controller `0x100` is a command binding with panel
   intent; ECU `0x101` values are reported evidence with raw-frame references.
3. The chart shows received samples as points and assumed holds as dashed
   lines. Legend names use their line colors; square checkboxes hide/show data.
   Select a dot or frame link to inspect the original bytes. History is bounded
   by the native retained window, not the entire recording.
4. **Stop**, then **Save recording**. Start another run after the recording has
   saved. This trial can save recordings but does not yet provide a recording
   catalog/reopen view. Its separate app identifier also gives it separate
   default storage from the ordinary workbench.

Snapshots refresh every 500 ms; virtual time moves only on Step. The Controller
properties also offer an optional **virtual** periodic command, 10–1000 ms.
It is off by default and never enables physical cyclic transmission.

## Operate the physical servo

Virtual rehearsal is optional for the presentation. Select **Physical** to use
the real ECU and gateway. An absent ECU does not automatically become simulated.
The planned general bench will select physical or simulated behavior per
participant; mixed physical/simulated nodes are not supported by this trial.

First follow the [actuator preflight](../../hil/docs/servo-actuator-preflight.md)
and [physical-bus safety procedure](../safety/physical-bus-and-automation.md).
Use current role/port, firmware, wiring, actuator and ownership evidence. Old
runs or this software guide are not permission for an agent to operate hardware.
The gateway fault investigation remains separate and unresolved.

1. Select **Physical**, then **Connect**. Review the exact endpoint/network.
   Confirm the current isolated setup. Choose either a physically disconnected
   and unpowered servo, or the powered profile with fresh GPIO/image hash and
   six physical declarations. Attached-but-unpowered is not supported.
2. **Connect & record** starts reception, recording and required audit, and
   copies this panel onto the exact pre-Arm attempt. It does not Arm or send a
   target. A failed connection/binding remains visible and does not retry.
3. **Arm**. For a powered profile, the first command is **Neutral · 500**.
   Wait for its controller result, then **Disarm**. For each subsequent named
   target, deliberately Arm again, operate the panel, inspect the result and
   Disarm. There is one target per grant, no automatic Arm or periodic sender.
4. **Stop & save** closes measurement resources and finishes the native files.
   Capture-stop, audit and optional trace outcomes are displayed separately.
   Use the independent physical servo power-off when needed: Disarm, Stop or a
   lost link is not physical power-off or motion-stop evidence.

The native owner keeps neutral-first, reduced target range, exact selection,
audit, fault and uncertain-command restrictions. A healthy background refresh
does not clear a physical control failure. **Sessions** explicitly selects an
existing native attempt after a reload/lost Connect reply; it never silently
chooses the newest attempt. **Close source resources** remains available for
cleanup. After an uncertain Connect has been found and closed, **Acknowledge
closed sessions** checks fresh inventory before permitting a new review. It
cannot clear a previous command fault or automatically reconnect. If no attempt
can be identified, the connection outcome remains unresolved.

Physical Node rows show latest native-decoded values. Model position is an ECU
report, not measured shaft angle; a controller transmit result alone does not
prove ECU acceptance or servo motion. The pending hardware investigation is
not fixed or verified by this UI change.

## Layout, settings and API

In Run, drag pane tabs into content areas to group or to an edge to split. Drag
dividers to resize. A drop preview identifies grouping or the split edge.
**View** reopens panes; **Restore layout** returns to Panel,
Signals and Nodes. These are presentation preferences and never control a run.
There are no detached OS windows in this trial.

**Project → Settings** separates Appearance, Run layout and AI/API access. Light and Dark
share signal and state meanings. Enable read-only or virtual-control MCP access
explicitly; the latter operates the same virtual owner. Physical automation
is not exposed. The new read-only `cansim_servo_bench_prepare` accepts complete
project JSON and returns its canonical form plus the virtual workspace document
for the existing workspace-open/control API. It neither stores files nor opens
hardware. See [virtual AI automation](virtual-ai-automation.md).

The [concept and evidence](../plans/servo-workbench-cycle.md) records the scope.
This is a single-controller/single-ECU CAN tracer, not arbitrary participants,
other physical protocols, a general model editor, or physical HIL proof.
