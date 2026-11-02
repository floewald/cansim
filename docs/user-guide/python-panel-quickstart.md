# Your first Python-defined panel

This example needs no ESP, servo or debugger. Python describes the workspace
and its panel. An explicit generator writes JSON. The native Rust engine
validates that JSON and runs the virtual model without Python.

For the complete run→chart/raw reference→Stop/Save→original-fact exercise, use
the [first engineering exercise](first-engineering-exercise.md). This page
focuses on authoring the config and panel.

## 1. Configuration and layout

Open `examples/motor-workspace/servo/` in your preferred editor. It contains
two authoring entrypoints. The generator supplies the names used below, so
neither file needs imports.

`config/workspace.py` defines the presets and the virtual status period:

```python
low = TargetAction(id="low", target_ticks=400)
high = TargetAction(id="high", target_ticks=600)
workspace = MotorWorkspace(
    name="Servo panel bench",
    status_period_ms=100,
    actions=(low, high),
)
```

`panels/main.py` uses references to those actions and supported readouts:

```python
panel = Panel(title="Servo controls")
panel.button("Low preset", action=actions.low)
panel.button("High preset", action=actions.high)
panel.value("Requested target", source=motor.requested_target_ticks)
panel.value("Reported target", source=motor.reported_target_ticks)
panel.value("ECU-reported model position", source=motor.reported_actual_ticks)
panel.indicator("Status received", source=motor.status_available)
```

Buttons refer to configured actions, rather than repeating target numbers or
writing callbacks. Labels/order belong to the panel. Start/Stop, units, raw
references and fault messages stay under host control.

## 2. Generate and validate

From the repository root, with Python3.10+ and the normal Rust toolchain:

```sh
mkdir -p target/workspace-tracer
python3 examples/motor-workspace/generate.py --workspace examples/motor-workspace/servo --output target/workspace-tracer/my-panel.json
cargo run -p cansim-cli -- workspace validate --input target/workspace-tracer/my-panel.json
```

Run the generator, not the two entrypoint files directly. Execute only trusted
Python: generation is ordinary local code execution, not a sandbox. Generation
refuses to overwrite an existing file; choose a new output name after editing.
Opening the resulting JSON never executes Python or opens hardware.

## 3. Open in Bench and operate

Using the separate **Fresh workbench** trial? Choose **Project → Configuration
source → Import JSON**, select the generated file, review and **Apply to draft**.
See the [fresh-workbench round-trip](workbench-reset.md#edit-python-and-bring-it-back-into-the-workbench).
The steps below describe the ordinary desktop entry.

In the desktop app, open **Bench**. Expand
**Open generated workspace**, enter the output file's absolute path, and choose
**Open generated workspace**, then choose **Open virtual operation**.

1. Choose **Start**. Time remains at0.
2. Choose **High preset**. Requested target becomes600. Reported status is
   unavailable until the model publishes it.
3. Choose **Advance100 ms**. Reported target is600 and model position is10.
   The raw status reference identifies the CAN observation behind that value.
4. Choose another preset and advance again. **Stop** freezes the
   run. **New run** starts from fresh state.

The plant begins at0 and moves at most one tick every10 ms. Both400 and600
initially move upward: these are positions, not direction buttons. Ticks are
fixture units, not degrees or measured shaft feedback. Refresh/navigation do
not advance time. This example uses manual virtual stepping, not real-time
execution. In desktop Operate, Start creates a managed recording in the
Settings directory's `virtual-motor` subfolder. A short progress strip shows
storage jobs; wait for completion before another action. Stop freezes the run;
choose **Save recording** separately to finalize it. In **Analysis**, expand
**Saved virtual recordings** to open original facts without running the model again.
See the [recording workflow](virtual-ai-automation.md#record-and-inspect-the-desktop-run)
for limits, failure handling and the matching AI tools.

## 4. Make one change

Change the title, label or order in `panels/main.py`, or change a preset in
`config/workspace.py`. Generate to a new filename and validate again. Stop
the current run before opening the new output. There is no file watcher or
automatic execution of edited Python.

Unknown action/source names and unsupported fields produce validation errors.
Start with this working example and change one thing at a time. See the
[full reference](motor-workspace.md) for constraints and recovery.

## Bounded inputs and gauges in the fresh workbench

The richer example lives in `examples/motor-workspace/rich-servo/`. In the
fresh workbench, Project → Configuration source → Workspace folder → Use example
folder locates it. Its panel includes:

```python
panel.target_input("Target", id="target", minimum=400, maximum=600, step=5, initial=500)
panel.gauge("Model position", source=motor.reported_actual_ticks, minimum=0, maximum=1000)
```

The input renders a number field and slider plus explicit **Send**. Moving or
editing only stages a value; Send validates the declared ID, range and step
against the frozen run definition. The gauge is read-only and shows no sample
until evidence arrives. Ticks remain model units. The ordinary legacy panel
entry does not render the input control; use the fresh workbench or the virtual
input API. Existing buttons/values/indicators remain compatible.

The native parser accepts these additive widget kinds in versions 2 and 3.
Older Cansim builds reject unknown kinds rather than silently changing them.
Input IDs are unique ASCII letters/digits/underscore/hyphen, 1–64 characters, beginning with a letter.
Bounds are integers within 0–1000, minimum below maximum, with a positive step
that divides the range; initial must align with that step. Gauge bounds are
integers within 0–1000 and require a numeric catalogue source. Powered physical
use additionally requires every input to stay within 400–600.

## Physical use and AI clients

The saved file grants no hardware authority. Copying supported presets/panels
to a physical attempt uses the separate [guarded workflow](motor-workspace.md#guarded-named-action-bridge-actuator-disconnected-only)
and optional servo preflight. A model position is never shaft-position proof.

An AI can help author the same files and interpret validation results today.
The first [local API/MCP server](virtual-ai-automation.md) can inspect and,
with operator permission, attach to the exact desktop run or operate a separate
standalone finite virtual workspace. Desktop attachment includes recording jobs
and saved-fact inspection; standalone remains memory-only. Neither exposes
physical control. No embedded chat or upload is needed for this example.
