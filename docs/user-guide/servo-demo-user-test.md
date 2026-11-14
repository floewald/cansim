# Try the virtual servo demo on your Mac

**UI route:** this guide describes the explicit legacy tool shell, launched with
`npm run tauri -- dev --config tauri.legacy.conf.json` from `apps/cansim-desktop`.
For the default Bench → Tickets → Run UI, use the
[engineering workbench guide](workbench-reset.md). Each native process has its
own runtime; opening this shell grants no hardware access.

This is a practical walkthrough for checking both **what works** and **how the
interface feels**. Allow roughly 15–25 minutes; stop whenever something is
confusing and note what you expected. It is useful feedback, not an exam.

This walkthrough uses only the virtual motor. It does not need an ESP, CAN
adapter, debugger or servo, and it does not move a physical motor. It does not
establish CAN FD, LIN or compatibility with an industrial ARXML matrix. The
new matrix explorer and panel editor have automated software evidence, but
their native visual usability has not yet been checked in this version.

## Start the app

Use an up-to-date Cansim checkout containing the matrix explorer, named-value
search and bounded linear conversions. On this Mac, the synchronized
worktree used to prepare the test is `cansim-workspace-ui.UlbzIc` under
`Documents/01_git_projects`. Its launch commands are:

```sh
cd "$HOME/Documents/01_git_projects/cansim-workspace-ui.UlbzIc/apps/cansim-desktop"
npm ci
npm run tauri -- dev --config tauri.legacy.conf.json
```

Leave the terminal open. The first install/build can take a while and may need
network access. This source-run route requires Rust, the macOS build tools and
the project's reference Node 24.21.0 / npm 11.19.0; see
[developer setup](../development/getting-started.md#frontend-runtime-and-validation)
if they are not available. Use the native Cansim window, not browser preview.
It should open in **Bench**. If a button is disabled, wait for an active job
to finish and read any visible message.

If **Open virtual servo demo** is disabled because an existing run is active,
stop that run first. Save an unsaved recording you want to retain before
opening another workspace; explicit discard gives up the chance to cleanly
save that attempt. Start records by default in the configured recording
directory. If macOS requests folder access or Start reports a storage error,
read the message and check the recording setting before proceeding.

## 1. Find a message, signal and named value

1. In **Bench**, expand **Matrix explorer** and choose **Open bundled servo
   matrix**. No run needs to be open or started.
2. In **Find a message, signal, label or CAN ID**, enter `0x101`. Select
   **ModelPosition**. You should see `ServoStatus`, eight bytes, frame bit
   position `0`, length `16`, unsigned little-endian encoding and a linear
   conversion of raw ticks divided by 10 to `%` of simulated model stroke.
3. Choose **Clear search**, then search for `Enable command`. Select
   **CommandFlags**. Its message is `ServoCommand`, ID `0x100`; its named raw
   values are `0: Disabled command` and `1: Enable command`.
4. Clear the search. In **Find an exact named raw value**, enter `1`: the
   command flag should be found. Try `999`: there should be no matches. Clear
   the search again; the two search fields filter together.

The shown raw range is what the bits can represent, not a declared safe or
valid operating range. These names are definitions, not values observed on a
bus. `OffsetProbe` is a parser example, not normal servo traffic. Ask yourself:
could you find the information without knowing where it was beforehand?

## 2. Run the virtual servo

1. In **Bench**, choose **Open virtual servo demo**, then **Open virtual
   operation**. The run should be **ready**; opening it does not start it.
2. In the virtual command area, choose **Start** and wait for the operation to
   finish. Virtual time stays at zero.
3. In **Panel**, choose **High preset**, wait, then choose **Advance 100 ms**
   and wait. The requested and reported target should be `600` ticks, and the
   reported *simulated model position* should be `10` ticks. Ticks are not
   degrees or a measurement of physical shaft position.
4. In **Graphics**, select the status marker. Follow its raw sequence to
   **Raw trace** and the selected-frame inspector. At virtual time `100 ms`,
   the status frame should have CAN ID `0x101` and bytes
   `0a 00 58 02 03 00 64 00`. Use the sequence shown in the app rather than a
   fixed number.
5. Optionally choose **Advance 100 ms** again and check that another status
   point appears. Virtual time moves only when explicitly advanced.
6. In **Raw trace**, try **Filter loaded raw table by CAN ID** with `0x100` to
   find commands, then `0x101` to find status frames. The count tells you how
   many of the currently loaded observations match. Choose **Clear CAN ID
   filter** to show them all again. This only filters the loaded raw table;
   ARXML interpretation and the chart remain unfiltered. It does not change
   capture or search older or saved recordings.

The **Matrix explorer** and **ARXML interpretation** are separate: inspecting
the matrix did not bind it to the run. To try trace decoding, find **ARXML
interpretation** in the raw trace area, choose **Select bundled ARXML example**
and inspect signal names and numeric raw samples linked to frames. For the
command frame, `CommandFlags` raw value `1` should also show its imported label
`Enable command`. For the `100 ms` status frame, `ModelPosition` raw `10`
should also show `1 %` of the simulated model stroke. The raw value and frame
remain visible. This percentage is not a physical measurement or a declared
valid range. If needed, choose
**Refresh ARXML**. Selection does not send traffic or change the original frame.

To connect the interpretation to the panel, return to **Panel**, find **Watch
a signal**, and choose `ServoStatus · 0x101 · classic_data · ModelPosition`.
The watch should show the latest retained raw value and its exact percentage;
if you advanced only once, this is raw `10` → `1 %`. Choose **Inspect watched
frame** to select its original frame. The percentage is a simulated model
interpretation, not physical shaft feedback. The watch is temporary and does
not change the panel controls.

## 3. Save and inspect the recording

1. Choose **Stop**; this freezes the run but does not save it.
2. Choose **Save** and wait for success. If saving fails, note the message;
   do not repeatedly click to make the error disappear.
3. Choose **Review saved recordings**. In **Analysis**, select the saved run,
   choose **Open virtual recording**, and wait. Look for **Finalized saved
   evidence**, the chart and **Original virtual facts**. Select a marker or
   fact to see its link to the original evidence.

The chart's displayed zero is the first status on the loaded page; the
original fact retains its run-relative timestamp. After restarting the app,
use **Find saved virtual recordings** in Analysis to discover earlier files.
If you want to open a different workspace, first save the current recording;
explicit discard is available if you deliberately give up clean Save.

## 4. Optional: create a panel

In **Bench**, expand **Project and panel authoring** and find **Create servo
panel**. Change the title, button labels or
target ticks, then choose **Preview servo panel**. The preview controls are
inactive. Enter an absolute path to a **new** JSON file and choose **Save new
servo workspace**. Existing files are not overwritten. Saving creates a
separate definition; it does not start or replace the current run. After the
current recording is saved, you can explicitly open the new file via **Open
generated workspace**. This is a two-preset template, not a general designer.

## What to tell us afterward

Short notes are enough:

- Which step did you reach? What worked, and what did not?
- Where did you hesitate, need to scroll/search, or expect a different action?
- Could you tell definition, requested target, reported model position, raw
  frame and saved evidence apart?
- Which screen would you hesitate to show your colleague, and why?
- If something failed, copy the visible message and the step; avoid sharing
  AI credentials, proprietary files or unrelated private information.

You can also send a screenshot of the confusing area if convenient. A real
servo demonstration is a later, separately authorized bench exercise; this
virtual walkthrough grants no permission to connect or operate hardware.
