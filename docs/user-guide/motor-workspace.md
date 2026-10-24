# Python-defined virtual motor workspace

WT1 is a finite command-line authoring/execution tracer. It is not yet the
desktop panel, an extensible model SDK or a physical servo controller.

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
not prove reverse motion. The upcoming interactive panel must make this meaning
visible and allow a later command within the same run.

Regenerate to a new filename, validate, then run it. For a quick timing change:

```sh
python3 examples/motor-workspace/define.py --output target/workspace-tracer/bench20.json --status-period-ms 20
cargo run -p cansim-cli -- workspace run --input target/workspace-tracer/bench20.json --action direction_1 --duration-ms 100
```

Expect five status observations at 20/40/60/80/100 virtual milliseconds. The
plant remains 10 ms: actual positions are 2/4/6/8/10 ticks, not the target 750.
Each run starts fresh; this command does not resume the previous motor state.

## Supported definition reference

The generated JSON is the Cansim-owned execution input. It can also be written
directly without Python. Files are at most 16384 bytes, UTF-8 JSON with no
unknown/duplicate fields. Version 1 has only these fields:

| Field | Required meaning and constraints |
| --- | --- |
| `version` | Integer 1; other versions rejected. |
| `profile` | Exactly `motor-target-v1`; this is not the older FD-status `motor-v1`. |
| `mode` | Exactly `virtual`; no physical profile or port field is accepted. |
| `name` | Nonblank, at most 120 UTF-8 bytes, no control characters. |
| `status_period_ms` | Integer 10..1000 inclusive, in 10 ms increments. Plant 10 ms and heartbeat 500 ms remain fixed. |
| `actions` | Exactly two objects, each with only `id` and `target_ticks`. |
| `actions[].id` | Unique 1..64 ASCII characters; first a letter, then letters/digits/underscore/hyphen. |
| `actions[].target_ticks` | Integer 0..1000 inclusive, fixture ticks—not degrees. |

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

## Human and AI authoring checklist

1. Start from the complete `define.py` example and the reference above.
2. Keep generated definitions separate from authored Python/native files.
3. Generate explicitly to a new output and run native validation.
4. Run the finite virtual example; inspect raw-linked status, not just a target
   echoed into a display. Unsupported fields are errors, not extension hooks.
5. Use the [workspace plan](../plans/python-defined-motor-workspace.md) for
   pending panel/model extensions. There is no general `defineSignal` API yet.

Curated API/reference/examples and real validation feedback are the initial
AI-friendly interface. RAG, a VS Code extension, drag-and-drop design, native
plugins and generated model scaffolding are later items—not prerequisites.
Physical use requires its own guarded application binding and
[servo preflight](../../hil/docs/servo-actuator-preflight.md).
