# First exercise: define, run, observe and save

**UI route:** this guide describes the explicit legacy tool shell, launched with
`npm run tauri -- dev --config tauri.legacy.conf.json` from `apps/cansim-desktop`.
For the default Bench → Tickets → Run UI, use the
[engineering workbench guide](workbench-reset.md). Each native process has its
own runtime; opening this shell grants no hardware access.

**Goal:** use one Python-defined panel to change a virtual motor target,
inspect the received result and reopen its original recording. No ESP, servo,
debugger or CAN interface is needed. This is manually stepped simulation,
not a real-time or physical-servo demonstration.

## 1. Choose the workspace

To try the demo immediately, open the native desktop app on **Bench** and choose
**Open virtual servo demo**. The bundled example is the same generated inert
JSON described below. Opening it prepares a virtual run; it does not start it
or connect to hardware. Continue at step 2.

To edit the Python definitions first, generate a separate file as follows.

The example already separates engineering configuration from presentation:

```text
examples/motor-workspace/servo/
  config/workspace.py    # Low400 / High600 target presets, status every100ms
  panels/main.py         # buttons, values and status indicator
```

Python runs only during explicit generation. The desktop runs validated JSON
through Rust; opening a workspace never executes its Python files. Use only
trusted authoring code. See the [panel quickstart](python-panel-quickstart.md)
to edit either file; no imports are required in those entrypoints.

From the repository root, choose a new output filename:

```sh
mkdir -p target/workspace-tracer
python3 examples/motor-workspace/generate.py --workspace examples/motor-workspace/servo --output target/workspace-tracer/first-exercise.json
cargo run -p cansim-cli -- workspace validate --input target/workspace-tracer/first-exercise.json
```

Validation should name **Servo panel bench**, without starting a run or
accessing hardware. Generation refuses an existing output; use a different
filename rather than overwriting earlier work.

## 2. Open and start

In the native desktop app:

1. If using your own generated file, choose **Bench**, expand **Open generated
   workspace**, enter its absolute path and choose **Open generated workspace**.
   Otherwise use **Open virtual servo demo** as described above.
2. Check the workspace name and virtual network setup, then choose **Open virtual
   operation**. Check the **ready** state. The **Next step** hint explains
   the normal sequence; it performs no action on your behalf.
3. Choose **Start**, then wait for its storage job to finish.

Virtual time stays at0. Start records by default in the Settings recording
directory's `virtual-motor` subfolder. A storage job temporarily blocks other
actions rather than queueing clicks. A permission prompt for a Documents file
is an OS folder-access decision, not a simulation fault.

## 3. Change a target and observe

1. In **Panel**, choose **High preset** and wait for completion. Requested
   target becomes600 ticks. No reported status exists yet.
2. Choose **Advance 100 ms** and wait for completion.
3. Check reported target600 and **ECU-reported model position10 ticks**.
   These are received simulated values, not a target echoed into feedback.
4. In **Graphics**, inspect the status marker. Its label/selection identifies
   an original raw sequence. Compare that sequence in **Raw trace**: status
   CAN ID is `0x101`, time100ms, payload `0a 00 58 02 03 00 64 00`.

Use the displayed sequence rather than a hard-coded number: managed recording
adds its own original facts. Advance another100 ms to see the next observed
status point. The graph shows received statuses in the current bounded raw
window; earlier observations may be omitted. The
[cyclic example](motor-workspace.md#first-cyclic-rest-bus-example-virtual-only)
uses deliberately different command send timing.

Choose another preset and Advance again without reconnecting or replacing the
run. The model starts at0: both400 and600 initially move upward. They are
position presets, not direction buttons. Values are fixture ticks, not degrees
or measured shaft position. Time changes only through Advance; moving panes,
refreshing or detaching the chart never drives the simulation.

Need more room? Use **Move / resize**, **Layout → Restore layout** or **Detach graphics**.
See [workbench layout](workbench-layout.md). The main window may need modest
scrolling; the detached graph shows the complete time axis at its default size.
Return to **Bench** for another definition or AI access. Workspace details holds routine provenance and
successful job details; pending jobs/errors stay visible.

## 4. Stop, save and inspect

1. Choose **Stop**. Stop freezes the run; it does not save it.
2. Choose **Save** and wait for successful completion.
3. After Save succeeds, choose **Review saved recordings**. This opens Analysis
   and expands the reader without opening or changing a selected recording.
   Select the run by its number and state, then choose **Open virtual recording**;
   wait for its read job. If a different recording was already selected, it
   remains selected until you choose another one.
4. Confirm **Finalized saved evidence**. The status chart shows only matching
   observations on the loaded page; select a marker, then expand **Original
   virtual facts** to inspect its original sequence, timestamp and payload.
   Select a fact in the table to link back to the chart. Changing pages replaces
   the displayed evidence and selection. The chart measures time from the first
   status on the loaded page, so its zero can change between pages. The selected
   original fact retains its run-relative virtual timestamp.

This reads an immutable original-fact page; it neither replays the model nor
exports the live display as evidence. A failed save/prefix is not finalized
evidence. Failed or uncertain operations are not retried automatically: read
the visible error and explicitly recover the snapshot/job as instructed.
Do not keep clicking Start or Save to make an error disappear.

The selector lists at most eight current-process recording handles. After a
restart, open **Analysis → Saved virtual recordings**, choose **Find saved
virtual recordings**, and open a candidate from the configured virtual folder.
The reader verifies it on Open; the candidate list alone does not prove that a
file is finalized. Discovery is bounded and does not replay or start a run.
Before opening another workspace, save any healthy stopped run you want to retain.

## The same exercise through an AI client

Use [shared-desktop MCP attachment](virtual-ai-automation.md#attach-to-the-desktop-workspace)
to operate the exact run visible in Operate. Access is off by default; an operator
must explicitly enable the appropriate grant. Standalone MCP owns a separate,
memory-only run and cannot substitute for this saved-recording exercise.

| Intent | Existing shared-desktop tool |
| --- | --- |
| Inspect current identity, state and revision | `cansim_session_inspect` |
| Install already-generated inert JSON, Ready only | `cansim_workspace_open` |
| Start / select `high` / Advance100ms | `cansim_virtual_start` / `cansim_virtual_action` / `cansim_virtual_advance` |
| Stop, then Save | `cansim_virtual_stop` / `cansim_recording_save` |
| Wait for an admitted storage/read job | `cansim_job_inspect` with its exact job ID |
| List and open original saved facts | `cansim_recordings_list` / `cansim_recording_open` / `cansim_recording_page` |
| Find and open a prior-process recording | `cansim_recording_discover` / `cansim_recording_catalog_open` / `cansim_recording_page` |

Use the current session token and expected revision from inspection for every
mutation. After a job finishes, inspect again for the settled revision; don't
resubmit the action to poll progress. See the linked API guide for exact
arguments, bounds and uncertainty handling. Python generation remains an
explicit trusted local step, not an MCP code-execution tool.

## What this does not prove

This exercise demonstrates the supported config→panel→virtual run→saved-fact
workflow. It proves neither physical CAN timing nor servo motion or gateway
reliability. A physical demonstration needs its own
[servo preflight](../../hil/docs/servo-actuator-preflight.md), deliberate
connection/authority and independent power-off. No permission is inherited
from completing the virtual exercise.
