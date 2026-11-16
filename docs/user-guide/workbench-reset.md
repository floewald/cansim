# Engineering workbench

This is the normal native **Bench → Tickets (optional) → Run** workbench over the existing Rust
owners. The older tool shell remains available with `tauri.legacy.conf.json`. The
complete first profile sends a target when Send or a panel preset is operated.
The ECU continues toward that target and publishes status; repeated target requests are
not required. “Rest-bus controller” means Cansim supplies that missing controller
behavior, not that every command must be periodic.

## Launch

Use the repository's Node 24.21.0 / npm 11.19.0 reference toolchain and existing
Rust/Tauri prerequisites, from this worktree:

```sh
cd apps/cansim-desktop
npm ci
npm run tauri -- dev
```

The normal window is **Cansim workbench**, on port 1420. The optional
`tauri.reset.conf.json` retains the earlier trial identifier and port 1424.
Projects saved in the trial remain in its separate app storage; they are not
automatically migrated. A browser URL alone has no native backend. Each native process owns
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
3. In **Run → Edit panel**, use the motor example or add target inputs, buttons,
   gauges, values and status indicators, up to 16 controls. Select a control to edit its label and named
   action/signal. Drag to reorder or use the up/down buttons. Edit the two target
   presets; powered servo operation requires 400–600 ticks. Neutral 500 and
   Arm/Disarm belong to Run and cannot be removed by the panel editor. **Done
   editing** returns to the control panel, chart and node values together.
4. **Save project** creates a new version on this computer. **Project → Open
   project** reopens a selected version. The active run uses a frozen copy;
   the UI pauses editing while it is active. Opening/saving does not run it.

The saved version contains the bench, its added nodes, gateway binding,
widget order/bindings and canvas positions. It never contains an Arm grant, preflight confirmations,
serial handles or a live run. Versions are in the app-local `servo-workbenches`
folder, with at most 128 saved versions in this trial. Existing files are never
overwritten. An invalid/incomplete file is reported instead of silently skipped.

Outside the separate CAN FD capture view, the top **Project** menu offers: New from motor
example, Open, Save version, Configuration source, Saved recordings and Settings.
Bench, Tickets and Run are working areas, not substitutes for file/project operations.

## Optional Tickets workspace

**Tickets → Local checks** runs the owned timeout regression or bounded model
comparison. **Tickets → Jira import** inspects a saved response and prepares
an authored result draft. Inputs survive navigation; nothing runs on opening
Tickets, and a ticket is not required for Start or recording. See
[local checks](local-ticket.md) and [offline Jira](jira-ticket.md).

## Add a CAN node and run the bench

Choose **Bench → Add node**, name its participant and select **On demand**,
**Periodic**, **Respond to CAN ID**, or **Listen only**. Choose Classic or FD
for the virtual network, and a Classic or FD data frame for each publisher.
Only standard IDs are supported; IDs 0x100–0x102 are reserved. Classic payloads
contain up to eight bytes. FD payloads use exactly 0–8, 12, 16, 20, 24, 32,
48 or 64 bytes; Cansim does not pad them. An FD responder matches an FD
trigger, while a Classic responder matches a Classic trigger. BRS and ESI are
simulated frame flags, not a physical controller state. The normal virtual **Run → Start** freezes the bench definition.
Press a panel control to send an on-demand message, or use **Step** to advance
time. A receive-triggered rule publishes its reply on the same virtual bus.
The trace retains original sequences and timing. Stop ends the measurement.
After Stop, save and reopen a configured recording to inspect its original
frames. Enabled desktop AI access exposes this same run through the attached configured tools; the older
finite MCP check remains an explicitly isolated route. Passive refresh follows
external changes without clearing lost-command uncertainty. Use Refresh state
to recover explicitly; stale commands refuse instead of acting on a new revision.
See [packaged AI workflows](packaged-ai-workflows.md).

Projects with additional nodes run the configured-node profile. The fixed
controller and ECU are passive participants in this profile; the physical
gateway stays outside the virtual bus. With no added nodes, Run selects
the servo fixture. Projects saved in the earlier v2 format also support
the one-shot network check on Bench. See the
[engineering bench walkthrough](engineering-bench-preparation.md) for the
Door project, named signal, Python panel, security receiver and terminal
tests. The [mixed FD example](../../examples/servo-workbench/mixed-fd.bench.json)
contains Classic and FD publishers and an FD responder. Version 4 documents
specify `can_mode` as `classic` or `fd`; earlier versions remain Classic.
Version 4 benches are currently refused by authored scenarios. These configured
nodes are virtual only and do not send to physical hardware.

## Finite CAN FD capture

Choose **Run → Finite capture** for the existing finite C5 receive workspace.
Its settings, source status, evidence pages and archive controls belong to a
separate owner from the motor/configured run. Navigation preserves its draft
and pending or uncertain operation. An active capture or attention state remains
visible with a return link from the other views. Selecting this mode only reads
state; physical approval and Start remain explicit. See the
[C5 capture guide](c5-capture-workspace.md) for UI and shared MCP use.
One bounded physical shared-owner capture has passed. Continuous recording,
live C5 charts and broader physical acceptance remain pending.

## Show the Python configuration

Choose **Project → Configuration source → Workspace folder**. **Use example
folder** locates the rich Python example in this development checkout; **Open
folder** reveals it in the file manager. To use your own copy, enter its absolute
path and choose **Link folder**. The folder must contain `config/workspace.py`
and `panels/main.py`. The link is local to this computer and saved project
version; it neither imports nor executes anything. A distributed app without
this checkout needs your own folder.

**Setup · Python** displays the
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
There is no arbitrary diagnostic behavior or physical periodic sender here.

## Edit Python and bring it back into the workbench

The working example is **`examples/motor-workspace/rich-servo/`**, with
[`config/workspace.py`](../../examples/motor-workspace/rich-servo/config/workspace.py)
and [`panels/main.py`](../../examples/motor-workspace/rich-servo/panels/main.py).
Open that directory in your editor, or copy it to your own workspace first.
The UI panel editor is optional: it edits the same bounded definitions, but
does not edit your original Python files.

From this worktree's repository root:

```sh
mkdir -p target/workspace-tracer
python3 examples/motor-workspace/generate.py --workspace examples/motor-workspace/rich-servo --output target/workspace-tracer/servo-panel-01.json
```

1. Edit the presets in `config/workspace.py` or labels/order in `panels/main.py`.
   Run the generator above; choose a new output name (`servo-panel-02.json`,
   etc.) after subsequent edits. The generator refuses to overwrite files.
2. In **Project → Configuration source → Import JSON**, choose the generated
   file. Native validation shows a preview of its name, panel, targets and
   status period. Choosing a file alone does not change the project.
3. Choose **Apply to draft**. This replaces the draft name, presets, virtual
   status period and panel; it clears any prior periodic virtual command.
   The gateway, network, participant names and canvas positions are retained.
   The imported panel opens in **Run → Edit panel** for inspection.
4. **Save project**, then **Done editing**. The next explicit Start/Connect uses
   this draft; an earlier run keeps its own frozen definition. Import is paused
   while a run or project operation is active. Cancel/Done without Apply leaves
   the draft unchanged.

A short software check for later: change `high` and its label to 550,
generate/import, select
Virtual, Start, choose High and Step once. Reported target should be 550 and
model position 10 after 100 ms. Stop and Save recording. This is virtual fixture
evidence, not physical servo feedback. Physical operation uses the existing
preflight below; import itself never grants permission or accesses a device.

Only generated **version 2** on-demand panel JSON (up to 16 KiB) is accepted by
this import. Versions 1 and cyclic 3 fail explicitly. Turn off the bench's
virtual cycle before exporting Python for this round-trip. Buttons, values and
status indicators, bounded target inputs and read-only gauges are supported.
Images and general rest-bus definitions remain later work. There is no automatic
Python execution or watcher. Saved portable JSON contains the validated
definition; the source-folder link is separate local metadata.

## Rehearse virtually

1. Go to **Run**, leaving **Virtual** selected. **Start** loads this project's
   validated panel and begins a recording. A physical gateway is not required.
2. Stage a target with the numeric field or slider, then choose **Send**; moving
   the slider alone sends nothing. Preset buttons send their named target once.
   **Step · 100 ms** advances the virtual
   clock. In **Nodes**, expand a participant with **+**, then its message, to see
   signals updating in place. Controller `0x100` is a command binding with panel
   intent; ECU `0x101` values are reported evidence with raw-frame references.
3. The chart shows received samples as points and assumed holds as dashed
   lines. Legend names use their line colors; square checkboxes hide/show data.
   Select a dot or frame link to inspect the original bytes. History is bounded
   by the native retained window, not the entire recording. The gear beside
   Signals opens colors, overlay/stacked layout and automatic/manual Y ranges.
   Overlay groups compatible units; stacked gives each signal its own range.
   A hollow point identifies an original value outside the chosen Y range.
   These are local display preferences, not measurement edits.
4. **Stop**, then **Save recording**. Start another run after the recording has
   saved. **Project → Saved recordings** opens a separate read-only catalog
   and original-fact review. Its chart covers the loaded page only; no lines
   imply continuity across unloaded facts. Done releases the reader and returns
   to the unchanged run. Physical recordings are not in this viewer. The trial
   has separate default storage from the ordinary workbench.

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

A target input is also copied and checked before Arm: its declared limits must
fit the powered 400–600 range. Send still requires a separate grant after the
neutral-first step; a staged target is not permission.

The native owner keeps neutral-first, reduced target range, exact selection,
audit, fault and uncertain-command restrictions. A healthy background refresh
does not clear a physical control failure. **Sessions** explicitly selects an
existing native attempt after a reload/lost Connect reply; it never silently
chooses the newest attempt. **Close source resources** remains available for
cleanup. After an uncertain Connect has been found and closed, **Acknowledge
closed sessions** checks fresh inventory before permitting a new review. It
cannot clear a previous command fault or automatically reconnect. If no attempt
can be identified, the connection outcome remains unresolved.

The owner retains at most eight attempts. **Release** removes an eligible closed
attempt from the in-memory Sessions list to make room; saved audit, trace and
diagnostic files remain at their original destination. Release requires a joined,
idle source, completed writers and no uncertain command. Session evidence is archived in the app data `guarded-release-archives` directory before release;
the displayed private archive includes the bounded source receipt, raw record details and faults. If
archiving fails, the attempt remains available. Faulted active-owner attempts
remain available for review because some evidence exists only in memory. A locally uncertain
operation cannot be released until its existing guards permit it. Release does
not finish files, clear faults, grant permission or prove actuator stop. Once
released, the old attempt ID no longer addresses a session; inspect or export
any needed session-bound report before release. This is a native desktop owner
operation, not a CLI or MCP physical-control capability.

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
hardware. Optional `workspace_document` accepts the generated version-2 JSON
inline and applies the same import composition to the returned inert draft.
It never changes the owner's current run, even with virtual-control access.
See [virtual AI automation](virtual-ai-automation.md).

The [concept and evidence](../plans/servo-workbench-cycle.md) records the scope.
Configured-node and motor measurements use separate virtual owners. See the
[engineering bench walkthrough](engineering-bench-preparation.md) for their boundaries.
