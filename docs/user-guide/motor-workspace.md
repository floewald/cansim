# Python-defined virtual motor workspace

The workspace supports finite command-line execution and a small native Bench
panel with explicit virtual stepping. Its saved definition stays virtual, not
physical permission or an extensible model SDK. The optional guarded bridge
below separately copies presets and an optional panel onto an explicitly
preflighted physical attempt.

## Try the desktop panel

For a shorter complete config/layout walkthrough, start with the
[Python panel quickstart](python-panel-quickstart.md).

For the generated servo panel without a file step, choose **Bench → Open virtual
servo demo** and follow the [first exercise](first-engineering-exercise.md).
The steps below describe the older generic **Bench → Open example**. No generation step is
required for the bundled example. Or paste the absolute path to your generated
JSON below and choose **Open generated workspace**. This reads the same strict
definition as the CLI; it never executes Python. Browser preview refuses the
interactive commands.

1. **Start** creates the model; virtual time remains0.
2. Select `direction_1 → target750 ticks`. Requested target changes, but no
   reported status exists yet.
3. **Advance100 ms** explicitly advances the native engine. With the example's
   100 ms status period, reported actual becomes10 ticks and reported target750.
   The status includes its original raw sequence and virtual timestamp.
4. Select another target and advance again within this same run. Both default
   presets initially increase position from0. To demonstrate reversal quickly,
   generate a definition with the second target0; it then reverses toward0 from
   the position reached by the first action.
5. **Stop** freezes the run, refusing further targets/advancement.
   **New run** creates fresh state/history from the same definition.

Time advances only through the explicit Advance button: there is no wall-clock
pacer, UI timer or continuous background motion. Refresh, navigation and Settings
do not advance/start/stop the run. Stop here is a simulation lifecycle action,
not a CAN Stop command or an actuator-stop claim. Runs end at60 s virtual time;
at most256 target input actions are admitted per run. Periodic frames in the
cyclic example below do not consume that input-action budget. New run discards the previous
in-memory run; neither live state nor its trace is saved to the definition.

The last64 original logical observations are displayed, with exact omitted-row
counts—not CAN loss. Latest status stays separately available even if its raw
row has left that window. Requested input and ECU-reported simulated feedback
remain distinct; ticks are not degrees or measured shaft position.

After a failed command reply, Refresh is required before more input. Stop stays
available for a displayed running run. If a replacement reply was lost or the
webview reloaded, **Recover current virtual workspace** explicitly reads the
native owner's current token/snapshot. It never starts or replaces a run and
is also available without a displayed token. There is no automatic reconnect,
retry or mount-time workspace access.

## First run

From the repository root, with Python 3.10+ and the normal Rust toolchain:

```sh
mkdir -p target/workspace-tracer
python3 examples/motor-workspace/define.py --output target/workspace-tracer/bench.json
cargo run -p cansim-cli -- workspace validate --input target/workspace-tracer/bench.json
cargo run -p cansim-cli -- workspace run --input target/workspace-tracer/bench.json --action direction_1 --duration-ms 100
```

Generation refuses an existing output; use a new filename after editing.
No packages, virtual environment or Python installation is needed to **run an
already-generated definition**. Python is used only by the explicit generator.
Do not execute unfamiliar Python: it is ordinary trusted local code, not a
sandbox. Opening/validating the JSON never executes Python or opens hardware.

The default 100 ms status period produces one status at 100 ms: requested
target 750, reported simulated actual 10 ticks. The first command is at virtual
time 0 and applies at the next strictly future 10 ms plant tick. Plant state
advances before status at a shared instant. No physical wall-clock delay or
measured shaft position is implied.

## Define your own panel with injected definitions

The example authoring workspace now separates behavior and layout:

```text
examples/motor-workspace/servo/
  config/workspace.py    # workspace, status period, two fixed presets
  panels/main.py         # ordered controls and readouts
```

The generator supplies `MotorWorkspace`/`TargetAction` to the config file, and
`Panel`/`actions`/`motor` to the panel file. These are two separate namespaces;
the names used at generation time still come from the generator.
The examples also import `TYPE_CHECKING` and put editor-only imports behind
that guard; those imports do not replace the injected runtime objects.
`config/workspace.py` must export
`workspace`; `panels/main.py` must export `panel`. Exactly these entrypoints run,
not every Python file in those folders. Normal Python helpers/imports remain
possible during **explicit trusted generation**, never in the running engine.
Run the generator, not `python3 config/workspace.py` or `python3 panels/main.py`
directly. The examples include a small static typing setup, not a Cansim editor
extension or a replacement validator.

To try this in VS Code, open `examples/motor-workspace` as the workspace folder
and use Python support with Pylance; its `pyrightconfig.json` identifies these
four bundled files and their editor-only definitions. Check that the editor
recognizes `Panel`, `MotorWorkspace`, and `motor` members. Interactive Pylance
completion has not yet been verified on the Mac; the same source was checked
with Pyright 1.1.407. If the whole repository is the workspace, configure the
editor to find this nested project or open it as a separate workspace folder.
See the [Pylance configuration guide](https://github.com/microsoft/pylance-release/blob/main/docs/howto/settings-troubleshooting.md).

The bundled stub describes only the examples' `actions.low` and `actions.high`;
it cannot infer action names from an arbitrary edited configuration. For other
IDs, use `actions["my-preset"]` or update a project-specific static stub, then
run the generator to validate the actual action references. Static checking
cannot enforce every runtime constraint or prove an output is safe. Opening a
file or running Pyright does not generate the JSON; generating executes the
trusted Python explicitly, and native JSON validation is authoritative.

To repeat the static contract with an installed Pyright, from the repository
root run `pyright --project examples/motor-workspace/pyrightconfig.json` and
`python examples/motor-workspace/check_editor_typing.py /path/to/pyright`. The
latter checks copied examples, deliberate misspellings and a non-execution
sentinel. The checker is optional developer tooling, not a runtime dependency.

For example, `panels/main.py` contains:

```python
panel = Panel(title="Servo controls")
panel.button("Low preset", action=actions.low)
panel.button("High preset", action=actions.high)
panel.value("Requested target", source=motor.requested_target_ticks)
panel.value("ECU-reported model position", source=motor.reported_actual_ticks)
panel.indicator("Status received", source=motor.status_available)
```

`actions.low` references the exact object declared in the config, not a repeated
string or a new target. Use `actions["my-preset"]` for an ID containing a hyphen.
The writer rejects a newly constructed action even if its ID/target match.
The stable ID is still serialized for native binding; there is no callback.

From the repository root:

```sh
mkdir -p target/workspace-tracer
python3 examples/motor-workspace/generate.py --workspace examples/motor-workspace/servo --output target/workspace-tracer/servo-panel.json
cargo run -p cansim-cli -- workspace validate --input target/workspace-tracer/servo-panel.json
```

Open that file's **absolute path** in Bench, switch to Operate, Start, select High preset and
Advance100 ms. Requested/reported target becomes600; reported model position
is10 ticks. The model starts at0, so both400/600 initially move upward; these
are position presets, not direction controls. Change a label/order or preset,
generate a **new output filename**, then Stop before loading it. Config/layout
edits are not watched or automatically executed. Version1 scripts and the
bundled fixed panel still work unchanged.

Supported Python signatures:

| Call / reference | Meaning |
| --- | --- |
| `Panel(title)` | Nonblank title, at most120 UTF-8 bytes, no control characters |
| `panel.button(label, action=actions.low)` | Existing configured action object; host Start/Stop remain separate |
| `panel.target_input(label, id="target", minimum=400, maximum=600, step=5, initial=500)` | Number/slider plus explicit Send in the fresh workbench; native frozen bounds/step validation; model ticks |
| `panel.gauge(label, source=motor.reported_actual_ticks, minimum=0, maximum=1000)` | Read-only bounded gauge; unavailable until receipt |
| `panel.value(label, source=motor.requested_target_ticks)` | Latest admitted intent; `None` before a target, not dispatch/controller proof |
| `motor.reported_target_ticks` / `motor.reported_actual_ticks` | Numeric value sources from actual supported simulated status; unavailable before receipt, never fabricated zero |
| `panel.indicator(label, source=motor.status_available)` | Whether supported status has been received; retained historical evidence, not freshness/health |
| `workspace.write(output, panel=panel)` | Explicit-import alternative to the folder runner; creates version2 one-shot JSON or version3 when `cyclic_command` is supplied |

Value/indicator source types cannot be interchanged. Use1..16 widgets in
declaration order; labels obey the title bounds. Numeric units and raw status
sequence/virtual-clock provenance remain host-owned. UI refresh/navigation do
not advance time. Stopped runs retain historical readouts; New run clears them.
After an uncertain reply the same Refresh/Stop recovery rules apply to custom
controls. No lifecycle widget, executable expression, arbitrary HTML, unbound
input or hardware endpoint is accepted. Target input limits/step/initial and
unique identifiers are validated by the generator and native owner; see the
[rich panel constraints](python-panel-quickstart.md#bounded-inputs-and-gauges-in-the-fresh-workbench).

Examples of actionable errors: `actions.missing: no configured action with this
ID`, `button.action: use the exact configured action object`, or
`panel.widgets[2].source: unknown source or wrong catalogue type`. Correct the
definition and regenerate; native validation remains authoritative.

The same validated panel can also be copied into Operate through the explicit
guarded binding below. It never replaces host connection/preflight, Arm/Disarm,
canonical neutral, faults or recording controls. No file grants hardware access,
Arm, neutral-first satisfaction or permission to move. Physical acceptance of
this new layout remains pending; software tests do not prove servo motion.

## Change a definition in any editor

Edit `examples/motor-workspace/define.py`:

```python
workspace = MotorWorkspace(
    name="Virtual motor bench",
    status_period_ms=20,
    actions=(
        TargetAction(id="direction_1", target_ticks=750),
        TargetAction(id="direction_2", target_ticks=250),
    ),
)
```

These objects describe a built-in Rust model. They are not callbacks, an async
API, or a compiler for arbitrary Python calculations. `direction_1` and
`direction_2` are fixed target presets, not held-button velocity controls. From
position0, either preset initially increases position; the second name does
not prove reverse motion. The interactive panel labels the fixed target
and allows a later command within the same run.

Regenerate to a new filename, validate, then run it. For a quick timing change:

```sh
python3 examples/motor-workspace/define.py --output target/workspace-tracer/bench20.json --status-period-ms 20
cargo run -p cansim-cli -- workspace run --input target/workspace-tracer/bench20.json --action direction_1 --duration-ms 100
```

Expect five status observations at 20/40/60/80/100 virtual milliseconds. The
plant remains 10 ms: actual positions are 2/4/6/8/10 ticks, not the target 750.
Each run starts fresh; this command does not resume the previous motor state.

## First cyclic rest-bus example (virtual only)

The `examples/motor-workspace/cyclic/` folder uses the same config/panel runner.
Its config adds named signal/message declarations:

```python
target = Signal(name="Target position")
command = CyclicMessage(name="MotorCommand", signal=target, period_ms=20)
low = TargetAction(id="low", target_ticks=400)
high = TargetAction(id="high", target_ticks=600)
workspace = MotorWorkspace(
    name="Cyclic virtual motor bench",
    status_period_ms=100,
    actions=(low, high),
    cyclic_command=command,
)
```

The panel still binds `actions.low` and `actions.high`. Here buttons **stage**
input for future deadlines, rather than sending immediately. Generate to a
new output and validate as usual:

```sh
mkdir -p target/workspace-tracer
python3 examples/motor-workspace/generate.py --workspace examples/motor-workspace/cyclic --output target/workspace-tracer/cyclic.json
cargo run -p cansim-cli -- workspace validate --input target/workspace-tracer/cyclic.json
cargo run -p cansim-cli -- workspace run --input target/workspace-tracer/cyclic.json --action high --duration-ms 100
```

In Bench, open its absolute path; switch to Operate, Start, **Stage high target**, then
**Advance100 ms**. Expect five command frames at20/40/60/80/100 ms and one
status at100 ms reporting target600/model position8. First transmission is at
20 ms, so the first eligible plant tick is30 ms. Compare this with the original
one-shot example's position10. The chart plots received status only and links
markers to raw sequences, using the bounded last64-observation window. Input
action count and cyclic sent-frame count are deliberately different.

Start alone emits no command without a staged input. Several actions before a
deadline select the last input. Changing input after a completed deadline cannot
rewrite it. Later deadlines keep their original phase, without host-clock
drift. Refresh/navigation emit nothing. Stop freezes simulation, not a CAN Stop
or actuator power-off. New run clears staged input/history. Time stays manually
advanced, bounded to60 s/256 input actions; periodic sends do not consume that
input-action budget. At a10 ms minimum period there are at most6000 command
frames, plus fixture status/heartbeat. The journal is finite, not an indefinite
bounded-memory or real-time system.

This first declaration supports exactly the existing motor command: standard
Classic CAN data `0x100`, DLC3, unsigned16-bit little-endian target at bit0,
range0..1000 ticks. The encoder supplies byte2=`0x01` and reserved fields.
`Signal` exposes `name`, `start_bit=0`, `bit_length=16`,
`byte_order="little_endian"`, `minimum=0`, `maximum=1000`.
`CyclicMessage` exposes `name`, `signal`, `period_ms` (10..1000 in10 ms steps),
`can_id=0x100`, `extended=False`, `frame_form="classic_data"`, `dlc=3`.
Alternate layouts/identities are rejected, not a general database codec or
arbitrary sender. Future examples can expand this supported vocabulary.

Cyclic files use version3 with required `panel` and `cyclic_command`; missing/
null/unknown/duplicate fields and version1/2 cyclic fields reject. Both the CLI
and desktop use native validation. The guarded physical binding refuses these
files entirely: it cannot silently drop periodic behavior or authorize cyclic
hardware traffic. Version1/2 behavior remains unchanged.

The CLI output is a finite report, not a canonical recording. Desktop Bench
now records managed runs by default and supports explicit Stop/Save/reopen;
see the [recording workflow](virtual-ai-automation.md#record-and-inspect-the-desktop-run).
Standalone MCP remains memory-only. Loading a workspace does not restore
runtime state or old authority.

### Create a servo panel in Bench

In Bench, expand **Project and panel authoring**. Under **Create servo panel**,
enter a title, two button labels and their target
ticks (0–1000), then choose **Preview servo panel**. The preview is inactive.
Enter an absolute path to a new JSON file and choose **Save new servo workspace**.
The file contains a virtual `motor-target-v1` workspace, and an existing file
is never overwritten. This creates a separate definition; it does not open or
start a run. Open the saved file explicitly when ready. The first editor is a
two-preset template, not a general widget or topology designer.

A stopped run with an unsaved recording must be saved or explicitly discarded
before another workspace or run can replace it. A failed recording cannot be
cleanly saved; discard abandons the clean-Save opportunity, but does not delete
attempt files or guarantee recovery of their contents. Running or busy work
must first settle. The desktop and [AI client](virtual-ai-automation.md) use
the same run and revision checks.

### Explore the servo matrix

In the legacy desktop shell, open **Bench** and expand **Matrix explorer**
to inspect the bundled servo definition before opening a run. Choose **Open bundled servo matrix**, search for
a message, signal or CAN ID such as `0x101`, and select a signal to inspect
its frame, bit layout and supported named values. Search for a name such as
`Enable command`, or use the separate raw-value field to find an exact value
such as `1`. These are definitions, not observed traffic. You can choose a local `.arxml` file within the
supported profile. A rejected file leaves the last successful definition
visible. The source is only inspected in memory: this does not bind it to the
active run, change a workspace, send traffic or save it as configuration.

The displayed raw range is what the bit encoding can represent, not a declared
valid operating range. The profile supports a limited `TEXTTABLE` of named
raw values; unlisted codes are not automatically invalid. A bounded linear
conversion and optional unit can also be shown. For the bundled `ModelPosition`,
raw model ticks divided by 10 give percent of simulated model stroke; this is
not a physical shaft measurement or a declared valid range. Other conversion
forms, declared ranges and ECU ownership remain unsupported. It is limited to
one CAN channel, 16 messages, 16 signals and a 32,768-byte source. It accepts
Classic data frames and explicitly tagged CAN FD data at exact lengths of
1–8, 12, 16, 20, 24, 32, 48 or 64 bytes. Choose the local
[wide FD matrix](../../examples/arxml/wide-fd-matrix.arxml) and select
`TailValue` to inspect a 16-bit signal beginning at frame bit 496.
Observed values belong to a separate trace. The [AI guide](virtual-ai-automation.md)
describes the equivalent read-only operation.

### Watch an interpreted signal near the servo panel

Select an ARXML interpretation in the virtual run's raw trace, then in
**Panel**, use **Watch a signal** and **Signal to watch** to choose a signal
from that run-bound definition. The watch shows the latest successfully decoded
matching observation in the retained window, including the raw value, any
supported label or exact conversion, and the original frame's sequence, time,
source and bytes. **Inspect watched frame** selects that original frame; if the
raw table's CAN ID filter hides it, the filter stays in place and the selection
is identified as hidden. **Refresh signal watch** checks the current selection.

No matching retained observation is shown as absent, not as zero. A later
rejected frame is reported separately rather than replacing a successful value;
earlier omitted observations are not a CAN loss count. This temporary watch is
not a saved panel widget, a command or physical shaft feedback. The separate
matrix explorer does not by itself bind a definition to the running workspace.
See the [AI guide](virtual-ai-automation.md) for the read-only operation.

### Try the virtual CAN FD matrix and trace

In the legacy desktop shell, open **Bench** and expand **Matrix explorer**.
Choose **Open bundled CAN FD matrix** and select
`ProbeValue` in message `ProbeFrame` (`0x321`). Its definition uses a 16-byte
FD frame and places the unsigned signal at bit 80. In Bench, expand **Isolated
protocol examples**. **Virtual CAN FD ARXML example** runs a separate virtual
frame and interprets its original
observation with this matrix. It shows the bytes, DLC and FD flags, plus raw
`677` and exact converted value `67.7` probe units. The digest identifies the
source definition. This synthetic probe is not the servo, an ECU measurement,
a recording or physical CAN FD evidence. See the [AI guide](virtual-ai-automation.md)
for the corresponding operation.

### Try the shared CAN and LIN timeline

In Bench, expand **Isolated protocol examples** and choose **Run virtual CAN
and LIN example**. The separate virtual run
commands the model toward 600 ticks and advances one shared clock to 50 ms;
the model position is 5 ticks. Its timeline shows the original Classic CAN
command and status observations alongside five LIN headers and responses.
At each 10 ms boundary, the CAN status appears before the LIN header and
response in this example's scheduler order. LIN response entries link to their
header sequence. CAN and LIN sequence numbers remain local to each protocol;
the report order is only the order of this example, not a mixed recording.

This does not connect or forward traffic between the protocols, use a physical
interface, or demonstrate physical timing. It is an owned virtual fixture, not
an imported ECU setup. The [AI guide](virtual-ai-automation.md) describes the
same example for permitted automation.

### Configure an isolated virtual motor project

In Bench, expand **Project and panel authoring**. **Configure virtual motor project** opens a separate finite virtual
simulation. Choose **Load two-motor project example** to populate two CAN
networks, their participants and ports, and explicit motor fixture bindings.
You can edit those fields and target ticks, add or remove networks, participants,
ports or fixtures, then choose **Validate project**. Each fixture needs two
distinct connected ports on the same network, one for its controller and one
for its motor; only one fixture may use each network. Valid targets are whole
model ticks from 0 to 1000. Validation reports unsupported or incomplete setups;
it does not run them.

After validation, use **Run validated project** to send one simulated command
per fixture and advance 100 ms. The result includes the frozen setup, model
positions and original observations with network and source identities. For
the bundled targets 600 and 0, the positions are 10 and 0 ticks. To retain a
setup, enter an absolute new file path and choose **Save new project**; an
existing file is not replaced. Later, use **Open saved project** with its path.
Changes after validation require validation again. The result describes a
separate, unrecorded run and does not alter the active servo workspace. The
fixture emits Classic CAN frames even when a topology permits CAN FD; it does
not simulate LIN or describe a physical motor. Its behavior is configured
explicitly rather than derived from imported ARXML. See the
[AI guide](virtual-ai-automation.md) for inline validation and execution.

## Supported definition reference

The generated JSON is the Cansim-owned execution input. It can also be written
directly without Python. Files are at most 16384 bytes, UTF-8 JSON with no
unknown/duplicate fields. Version 1 has only these fields:

| Field | Required meaning and constraints |
| --- | --- |
| `version` | Integer1 without `panel`,2 with required `panel`, or3 with required `panel` and `cyclic_command` as described above. Other combinations rejected. |
| `profile` | Exactly `motor-target-v1`; this is not the older FD-status `motor-v1`. |
| `mode` | Exactly `virtual`; no physical profile or port field is accepted. |
| `name` | Nonblank, at most 120 UTF-8 bytes, no control characters. |
| `status_period_ms` | Integer 10..1000 inclusive, in 10 ms increments. Plant 10 ms and heartbeat 500 ms remain fixed. |
| `actions` | Exactly two objects, each with only `id` and `target_ticks`. |
| `actions[].id` | Unique 1..64 ASCII characters; first a letter, then letters/digits/underscore/hyphen. |
| `actions[].target_ticks` | Integer 0..1000 inclusive, fixture ticks—not degrees. |

Version2 has the same execution fields plus `panel: {title, widgets}`. Each
widget has only `kind`, `label` and either `action_id` (`button`) or `source`
(`value`/`indicator`). Source IDs are the four `motor.*` names listed above.
Titles/labels are bounded plain text,1..16 widgets, and all references must
resolve with the correct type. Unknown/duplicate keys, null/missing version2
panels and version1 panels reject the whole input before owner replacement.

The run command requires an exact existing action ID and integer duration
1..60000 virtual milliseconds. Files with callbacks, arbitrary frames, paths,
physical mode or extra fields fail validation. The native reader is
authoritative even if a generator produced the file; generation is not proof
of validity. Example error:
`actions[1].target_ticks: motor target 1001 is outside the range 0..=1000`.

Inputs must be regular local files; symlinks, devices and FIFOs are rejected
before opening. The descriptor is checked again after opening. This is not
protection against an adversary concurrently replacing filesystem paths; do
not use an untrusted, concurrently modified directory as a workspace source.

The report marks virtual logical delivery and hardware absence explicitly.
Status samples link to original observation sequences; sequence/timestamp
integers are decimal strings to preserve precision for JavaScript consumers.
No status is invented before a configured publication. The separate final
simulated plant position is model state, not a received status sample.

## Guarded named-action bridge (actuator disconnected only)

The same saved definition can now supply named targets to an **explicitly
selected guarded-v2 attempt** in Operate. It is an immutable copied action map,
not a mode change to the virtual run/file and not powered-servo permission.
Hardware operation still requires a separately authorized isolated-bench
preflight. The default Connect profile requires the servo to be disconnected
and unpowered; never tick that confirmation for an attached powered servo.
The separate opt-in powered profile below does not inherit that confirmation
or silently retarget a virtual workspace.

After such a separately authorized connection, and **before Arm**, enter the
absolute generated JSON path under **Copied workspace actions** and choose
**Bind workspace actions**. Opening/binding never executes Python, connects,
arms or sends a command. Native validates the same bounded version1/version2 input as
the CLI and copies its name/targets and optional panel into this exact attempt. Binding is once
per attempt; file edits cannot silently change it afterward.

For version2, the custom buttons/readouts replace only the fixed preset area;
version1 keeps its original named buttons. The panel's requested target means
the latest successfully **staged** intent, including the host's neutral500,
not a click echo, queued request, persisted audit or confirmed send. Original
request ID/preparation time stay visible outside the layout. A refused command
cannot update it; cancellation or later failure does not erase its history.

Reported values require an actual supported fixture status from this attempt's
capture scope. Before receipt they show **No status received**, not zero. Once
received, zero is a real value. The host retains the last supported status,
its raw index, scope, device time and host receipt time after display eviction
or source close. This is **historical receipt**, never current freshness,
continuity, health or command permission. An illuminated status indicator is
not a connection-health check. A fresh attempt inherits no old readouts.
Neither these values nor a panel label prove physical shaft position.

Then the existing Arm grants one command. Choose the displayed named target;
the UI sends only its action ID, and native resolves the copied target under
the same selection/audit/grant rules. Numeric target submission is disabled
and refused on a bound attempt. Explicit Disarm, capture Stop, resource close
and file finishing retain their existing distinct meanings. A new connection
starts unbound. Do not automatically retry an uncertain command.

For another movement, keep that connection open: after confirmed current-cycle
Disarm **and** a settled command outcome with acknowledged audit, explicitly
Arm again, then choose a target. No automatic re-arm or resend occurs. The
copied action map and earlier command history stay on this same attempt.
Disarm is not actuator-stop proof, and a controller terminal is not shaft
feedback. Missing/uncertain outcomes or faults block new cycles.

Native now uses a growing required audit, not a32-cycle lifetime limit. The
current profile reserves64 MiB for `commands.audit`, independently of optional
traffic recording Settings. It reserves a whole next cycle before Arm; when
that capacity cannot be reserved, new Arm is unavailable while receiving and
optional recording continue. There is no automatic reconnect, deletion or retry.

The live table keeps the last64 historical commands plus at most3 active ones.
Its exact omitted-row count is display eviction, not missing CAN frames; saved
audit retains the original history. Growing audit can be reopened through the
bounded application page reader; the old finite whole-archive reader deliberately
refuses it. A general saved-audit UI is not yet provided. Full-prefix verification
is sequential, not instant indexed seeking. Representative long-duration/load
and physical soak acceptance remain pending; do not treat storage support as
a hardware-reliability guarantee.

An unavailable bind reply inhibits new input until a fresh passive snapshot
resolves which map, if any, was installed. That recovery does not clear an
observation/command failure latch. The display retains the copied map after
resource close as historical context. Command audit stores exact target intent
and results; the Python source/action-name mapping is not a persisted project
catalog or new audit schema.

This bridge retains the existing0..1000 CAN range **only with the actuator
disconnected**. The same-connection cycle policy is implemented in software, not
physically accepted. CAN status is simulated
position, not measured servo feedback. See the [WT3 plan](../plans/python-defined-motor-workspace.md#wt3a--named-workspace-actions-on-the-existing-disconnected-actuator-bench)
and [servo preflight](../../hil/docs/servo-actuator-preflight.md).

## Optional powered-servo profile — software prepared, HIL pending

No hardware run is authorized by these instructions. Complete the separate
[physical preflight](../../hil/docs/servo-actuator-preflight.md) first, including
verified external supply, actual connector pinout, selected free ECU GPIO,
shared ground, mechanical clearance and independent physical servo power-off.
Deploy the matching optional servo-enabled ECU image separately under the
manifest/role/port procedure; the normal default ECU does not output PWM.

For the two reduced-range presets, explicitly generate a **new** virtual file:

```sh
python3 examples/motor-workspace/define_servo.py --output target/workspace-tracer/servo-presets.json
cargo run -p cansim-cli -- workspace validate --input target/workspace-tracer/servo-presets.json
```

It contains `direction_1=600` and `direction_2=400`, not a runtime script or
physical permission. Existing files are not overwritten. The default750/250
example remains valid virtually/disconnected but is refused for the servo.

In Operate choose **Actuator policy → Powered servo demo**, then enter the
verified ECU PWM GPIO and exact lowercase64-hex SHA256 of its deployed image.
Confirm the six actual preflight checks, including matching servo-enabled ECU
configuration/no boot pulse and independent power-off. The native validator
refuses missing/contradictory declarations before opening. Do not guess values
or use a synthetic test image/hash as physical preflight. Connect only begins
capture; it neither arms nor moves the servo. Declarations are copied onto this
attempt; draft edits/file edits cannot retarget it. A failed/lost Connect reply
requires fresh declarations, not automatic retry; inspect owned attempts.

When a separately authorized run is ready:

1. **Before the first Arm**, bind the absolute path to `servo-presets.json`.
   The saved file and Bench session remain virtual; named targets and any
   version2 panel are copied. The folder-generated `servo-panel.json` above is
   also valid here with400/600 targets; it does not configure the physical ECU's
   status period. Neutral can be tested without a binding, but a binding cannot be
   installed after any Arm on that attempt.
2. Explicit **Arm → Send neutral500** uses one grant and the required audit.
   First direction targets, numeric target calls and named aliases for initial
   neutral are refused. No neutral command is sent automatically.
3. Observe the controller terminal, **Disarm**, and verify safe neutral PWM/
   output independently before movement. ControllerSuccess alone is not ECU
   receipt, PWM acceptance or measured neutral. The host cannot detect an
   ECU-only reset; after a noticed reset, remove servo power and use a fresh
   preflight/run. The ECU's independent neutral-first guard remains required.
4. After settled Disarm and audit/boundary acknowledgements, explicitly Arm
   again and select either400/600 preset. The connection stays open. Each new
   command still needs a fresh grant; no implicit renewals, retries or cyclic
   output are added. Numeric sending stays disabled in this powered profile.

`servo-preflight.json` is a create-new, synced operator declaration beside the
audit, written before serial open; setup/storage failure can leave it absent
or incomplete. It records assertions and intended image/GPIO, **not measured
hardware or deployment proof**, and is never loaded to restore authority.
The existing required audit records exact target/dispatch/results separately.
Disarm, capture Stop, lost communication and resource close do not remove
servo power or prove zero motion/torque. Unexpected motion/chatter/heating or
supply trouble requires the independently verified physical power-off.

Software checks use scripted I/O with the real owner/storage and producer DTOs.
Connected native-window, actual powered operation, timing, motion and long-run
acceptance remain pending. Do not call simulated status shaft feedback.

## Human and AI authoring checklist

1. Start from the complete `define.py` example and the reference above.
2. Keep generated definitions separate from authored Python/native files.
3. Generate explicitly to a new output and run native validation.
4. Run the finite virtual example; inspect raw-linked status, not just a target
   echoed into a display. Unsupported fields are errors, not extension hooks.
5. Use the [workspace plan](../plans/python-defined-motor-workspace.md) for
   pending panel/model extensions. `Signal`/`CyclicMessage` currently describe
   only the fixed motor command above, not a general message database/codec.

Curated API/reference/examples and real validation feedback are the initial
AI-friendly interface. The [local MCP tracer](virtual-ai-automation.md) now
adds bounded virtual inspection/control for compatible clients, in its own
process-owned session using this same application engine. RAG, a VS Code
extension, drag-and-drop design, native
plugins and generated model scaffolding are later items—not prerequisites.
Physical use requires its own guarded application binding and
[servo preflight](../../hil/docs/servo-actuator-preflight.md).
