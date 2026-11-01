# Fresh workbench trial

This is the isolated `codex/workbench-reset` UI experiment. It connects a new
desktop shell to the existing Rust virtual workspace. It does not replace the
ordinary Cansim entry or operate physical hardware.

## Launch

From this worktree, with the repository's Node 24.21.0 / npm 11.19.0 reference
toolchain and existing Rust/Tauri prerequisites:

```sh
cd apps/cansim-desktop
npm ci
npm run tauri -- dev --config tauri.reset.conf.json
```

Look for **Cansim · Fresh workbench** and the **UI TRACER** label. The reset
configuration uses port 1424 and its own app identifier. A browser URL alone
does not have the native backend. Each native process owns its own virtual run;
this window does not attach to a different running Cansim instance.

## Try one small workflow

1. **Start** loads the bundled virtual motor fixture and begins a recording.
2. Choose a target and **Apply target**. Requested and reported values are
   separate; applying a target does not itself create a received sample.
3. Choose **Step** to advance virtual time by 100 ms. Watch the Motor ECU row
   change in place. The chart adds actual received samples, connected by dashed
   assumed holds. The legend names use their line colors; its square checkboxes
   hide/show each dataset. Select a dot or frame link to inspect original bytes.
4. **Stop**, then **Save**. **Run → New run** becomes available after saving.
   This trial does not include the recording catalog or reopen UI.

“Live” here means a passive refresh of the current native owner's snapshot
every 500 ms. Time advances only on an explicit Step. It is not a wall-clock
simulation or physical servo measurement. The two configured participant rows
are the host Controller and simulated Motor ECU; this is not network discovery.
Chart history is bounded by the native retained window, not the whole recording.

## Arrange and inspect

Drag a pane's tab into another pane's content area to make a tab group, or to
an edge to split. Drag dividers to resize. Use **View** to reopen a closed pane
and **View → Restore layout** to return to Controls / Signals / Nodes. Layout
is a local preference; moving or closing a pane does not change the native run.
Narrow panes scroll internally. There are no detached OS windows in this trial.

The sliders icon opens **Settings**, with separated Appearance and Workspace
sections. Light and Dark share the same signal/state meanings. The bottom bar
shows run phase, virtual time and recording state; failures appear above the
work area. After an uncertain reply, inspect the error and use **Refresh state**
before another command; background polling does not dismiss the error.

## What to judge

Try finding the target control, reading current node values, selecting one
sample, hiding a signal, and restoring the layout without instructions. Note
where you hesitate or where a label does not tell you what will happen. That
feedback is more useful than choosing a framework or drawing a finished UI.

The [slice plan](../plans/workbench-reset.md) records engineering evidence and
the remaining limits. Hardware setup, protocol-specific editors, continuous
acquisition, AI access grants, and the old development tools are outside this
screen's trial. Existing application/API contracts remain unchanged.
