# Arrange the virtual workbench

**UI route:** this guide describes the explicit legacy tool shell, launched with
`npm run tauri -- dev --config tauri.legacy.conf.json` from `apps/cansim-desktop`.
For the default Bench → Tickets → Run UI, use the
[engineering workbench guide](workbench-reset.md). Each native process has its
own runtime; opening this shell grants no hardware access.

The first dockable workbench is virtual-only. It rearranges views of the same
application run; it does not connect an ESP, grant control or create another
simulation. Hardware measurement layout remains a separate follow-up.

## Use the panes

Open **Bench** and the example or a generated Python workspace. Bench shows the
fixed virtual motor setup as host, virtual CAN and simulated ECU; it does not
discover physical devices or provide topology editing. Choose **Open virtual
operation** or **Operate** for **Graphics**, **Panel** and **Raw trace**.
The top virtual command area contains Start/Advance/Stop/Save and the run state;
while a run is active it remains visible across workspace and Settings
navigation. Recording failures, active storage and uncertainty remain visible.
Choose **All**, **Panel**, **Graphics** or **Raw trace** in the top View group
to focus the document.
Changing views does not change the run, and **All** restores the docked panes.

- Drag a pane title to change its position, or open **Move / resize** and use
  **Move earlier** / **Move later** without dragging. The controls and evidence still belong to the same
  run. Moving a pane is not a simulation action.
- Use **Width** inside **Move / resize** to change the working proportions. **Layout → Restore layout**
  restores the default presentation only; it does not reset the model, recording
  or selected target.
- **Detach graphics** opens the graph in a native window. Its source label
  identifies the exact virtual instance/run. **Re-dock**, or closing that
  window, returns to the main document without Stop or Save.

Select a raw sequence in **Raw trace** or a chart marker to link the same
original sequence across these views; selecting a frame without a plotted
sample does not invent a chart point. The inspector shows the selected original
frame and any retained status with the same raw sequence. It reports when the
selected frame is outside the loaded raw window instead of substituting a newer
frame or status.

The signal legend sits to the right of the virtual graph. Select a name or
checkbox to show or hide that signal; its name uses the same color as its plotted
observations. The legend shows the last loaded value, unit, time and raw-frame
reference, or an explicit empty/invalid state. These are retained observations,
not a freshness guarantee. Visibility only changes the view, not the run or
recording. Other charts retain their searchable signal catalog.
The virtual motor's position and target share one plot and value axis because
both use the same ticks scale. If signals do not share units and bounds, they
retain separate axes rather than being overlaid misleadingly.
**Time navigation** contains fit, window duration, pan, zoom and reset controls;
the current view mode and follow/pause action remain visible. These change the
view only, not the virtual run or recording.
**Workspace details** contains session identity, run semantics, recording
explanations and the last successful job. **Virtual run / revision** in the
graph expands its source identity without pushing routine prose ahead of data.
Active recording progress, errors and uncertainty remain visible. Existing
valid width preferences survive updates; use **Restore layout** to adopt the
current defaults. In narrow panes, scroll the signal lanes horizontally to see
the full time axis.

**Workspace setup** and AI access are in **Bench**. Opening another definition
and recovering the current owner remain explicit actions. Changing between
Bench and Operate does not disconnect or stop anything. The default puts
Graphics beside Panel and Raw trace below; existing saved layout preferences
remain in place until **Restore layout** is chosen.

Pane widths are preferred sizes from200 to1200 pixels; wrapping adapts them to
the available document width. Saved layout input is bounded and validated before
use (at most2048 UTF-16 code units). Layout does not store the current virtual
source or credentials. This first slice supports one detached graphics window;
close an old source before deliberately detaching another.

Both the one-shot and [Python cyclic example](motor-workspace.md) show the
received status samples in the current bounded raw window. Older observations
may be omitted; the separately displayed latest status can refer to a raw row
outside that window. All units remain fixture ticks, not degrees or measured
servo feedback. Raw sequences and virtual timestamps keep their original meaning
in either window.

Each graph has its own presentation cursor. Cross-window cursor linking and
saved monitor geometry are not implemented by this first slice.

## Ownership and recovery

The detached window follows only its selected run. If New run, workspace
replacement or an app restart invalidates that source, the old view must show
it as unavailable/historical rather than silently following a different run.
Close it and deliberately detach the new source when needed. Closing a view
does not stop execution, finalize a recording or prove an actuator stopped.

Readouts are explicitly **last-settled snapshots**, not live-source/freshness
proof. A replacement between read and delivery can leave labelled old-source
evidence visible until the next passive validity read rejects it. The view then
stays unavailable; it does not retry into another run. Meanwhile the main
document can show the new run's inline graph without pretending the old child
has switched sources.

Only bounded pane order/size preferences are retained. No credential, source
token or recording fact is stored as layout. Invalid preferences fall back to
the default; Restore affects presentation, not capture or authority.

Saved recording inspection remains separate from the live panes. See the
[recording workflow](virtual-ai-automation.md#record-and-inspect-the-desktop-run)
for Start, Stop, explicit Save, failed prefixes and original-fact paging.
Rearranging live views never exports their rows as recording truth.

In **Analysis**, choose **Saved virtual recordings** to find and inspect those
facts, or select the separate completed motor-v1 example or development/fake
recording views from **Analysis source**. Switching sources hides the other
surfaces without closing the reader or changing the active virtual run. Native
Analysis starts with saved recordings; the read-only browser preview starts
with its available example.

The saved recording chart uses the persisted motor-target profile to decode
matching observed status frames in the loaded page. Markers and the raw fact
table share selection and original sequence IDs; the chart's time axis is
relative to the first status in that page. There are no implied lines between
samples. Values are simulated model ticks, not measured shaft position.

## AI operation

The same native application owner remains visible through the
[MCP adapter](virtual-ai-automation.md). A detached graph neither creates another
AI session nor changes its grant, revision or virtual clock. Layout gestures
are presentation-only; supported execution and recording operations remain
structured application tools, not screen-scraping workflows.
