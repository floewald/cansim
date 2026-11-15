# Run the owned timeout ticket

LOCAL-001 is a synthetic regression example, available without Jira, hardware or
company files. In **Tickets → Local checks**, choose a
receiver model and test case, then **Run ticket regression**. This creates an
isolated finite virtual session and leaves the current workspace unchanged.

The **faulty** receiver waits 400 ms before marking a value stale; the ticket
requires 300 ms. With **Telemetry stops**, expect **FAIL / symptom reproduced**.
Choose **corrected** and rerun to get **PASS / symptom not observed**. A valid
message exactly at the deadline keeps the receiver healthy. Wrong bus, extended
identifier, wrong frame form or wrong length must not refresh it. **Evidence gap**
returns **INCONCLUSIVE** for either model.

FAIL describes the modeled behavior violating the ticket, not a broken test
runner. A passing regression suite correctly detects the intentional failure.
The last value remains visible when stale. Raw references link evaluations to
original virtual bus observations; the delivery table identifies receiver-layer
suppression separately from traffic that remains visible on the bus. The gap
case omits a declared interval of observations/evaluations; absence there is not
proof of silence. This does not explain the historical physical gateway fault.

## Script and AI access

An explicit software-only command prints the same structured report as the UI:

```text
cargo run -p cansim-automation --example local-ticket -- faulty missing
cargo run -p cansim-automation --example local-ticket -- corrected missing
cargo run -p cansim-automation --example local-ticket -- corrected evidence_gap
```

Redirect stdout to a chosen file if you want to preserve the JSON. Exit success
means the example executed and returned a report; inspect `verdict` for the
assertion outcome. The UI retains its report in memory only. No capture archive
or arbitrary ticket compiler is created by this example.

An authorized local MCP client calls `cansim_local_ticket_run` with:

```json
{"model":"faulty","case":"missing"}
```

Models: `faulty`, `corrected`. Cases: `missing`, `at_deadline`, `wrong_bus`,
`extended_id`, `wrong_form`, `wrong_length`, `evidence_gap`. Unknown or duplicate
fields refuse. Virtual-control permission is required; read-only clients cannot
start an example. An attached call is explicitly isolated and does not replace
or advance the active workspace; there is no active-workspace revision input.
No files, hardware, Jira or network links are accessed by the operation.

Results include fixed ticket/scenario/model versions, model and case, definition
digest/channel, required and modeled timeout, exact decimal nanosecond clocks,
original frame sequences/bytes, delivery/acceptance decisions and evaluations.
`implementation` retains a SHA256 identity of embedded scenario, freshness,
clock/bus/journal/frame and ARXML decoder source inputs plus the dependency lock.
It identifies the tested source profile, including uncommitted source edits;
compiler/options and executable hash are not included. Reports have at most
8 frames and 9 evaluations. They describe bounded in-memory virtual evidence,
not durable recording or physical completeness. Native rendering/HIL evidence
is not established by the software tests.

See the [ticket specification](../plans/ticket-001-status-timeout.md) and
[future ticket/Jira workflow](../plans/ticket-reproduction-workflow.md).

## Compare a bounded set of cases

In the same LOCAL-001 section, use **Compare receiver models**. Select a baseline,
candidate and 1–7 cases, then **Compare selected cases**. Nothing runs on opening
the view. Each case runs once per side in selection order; inputs stay disabled
until completion. Changing a selection clears the previous comparison.

The default faulty → corrected comparison has five improvements, one unchanged
pass (valid message at the deadline) and one inconclusive (evidence gap).
Reversing the models exposes five regressions. Comparing the same model gives
unchanged pass/fail rows; an evidence gap remains inconclusive. There is no
aggregate green verdict that hides unknown cases. Expand **Original reports**
for both complete reports, including raw frames, evaluations and identities.
This compares built-in profiles in the current build, not historical binaries.

MCP virtual-control clients use `cansim_local_ticket_compare`:

```json
{"baseline":"faulty","candidate":"corrected","cases":["missing","at_deadline","evidence_gap"]}
```

Or use the same application operation from the command line:

```text
cargo run -p cansim-automation --example local-ticket-compare -- faulty corrected missing at_deadline evidence_gap
```

All model/case names are the same as the single run. Empty, duplicate, unknown
or over-seven selections are refused as a whole before execution; extra or
duplicate JSON fields refuse. The result contains `rows` in selection order,
each with `row_index`, `comparison`, `baseline` and `candidate`. Comparison values
are `regression`, `improvement`, `unchanged_pass`, `unchanged_fail`, `inconclusive`.
Raw sequence references and virtual clocks belong to one row and side, never a
combined chronological trace. Both original reports retain their source and
ARXML identities; the comparison adds no evidence of its own.

Maximum 14 finite runs, 112 frames and 126 evaluations; the full MCP reply stays
below 262144 bytes. This synchronous operation has no cancellation or retry loop.
Losing a client connection does not undo an admitted run. Results are in memory,
with no active-workspace changes, hardware access or publication. Read-only or
revoked clients cannot start a comparison. Script exit success still means that
a report was produced, not that every modeled behavior passed.

## Author your own configured scenario

**Tickets → Scenarios** accepts an editable JSON recipe. Open an existing file,
or **Load example**, edit, **Validate**, then explicitly **Run scenario**.
**Save as new file** saves validated JSON without overwriting another file.
Opening, editing, saving and switching tabs do not execute a run. Editing clears
old results; an uncertain run reply is never automatically replayed.

The editable [missing-door example](../../examples/scenarios/missing-door.scenario.json)
expects one `door_ecu` frame by 100 ms but supplies only an Advance, so its
verdict is **fail**. Append `{"kind":"send","nodeId":"door_ecu"}` to
`operations` after that Advance: the send at exactly 100 ms passes. Advance
another millisecond before sending and the assertion fails again. Change the
configured payload or assertion `data` to test mismatched bytes. This is explicit
controller stimulus/configuration, not electrical error injection.

The version-1 recipe contains `scenario_id`, an inert `ticket_reference`, exact
`bench_document` JSON text, `operations` and `assertions`. Initial conditions are
the configured engine's fresh startup at time zero. Arbitrary ECU initial state,
CAPL/Python execution and ticket prose compilation are unsupported. Each assertion
has a unique `id`, exact configured `source`, inclusive `from_ms`/`to_ms`, and
`expected` frame count. Optional `can_id` and `data` restrict matching Classic
frames. The window must lie inside the recipe's total explicitly advanced time.

Limits: 32768 UTF-8 document bytes, 256 operations, each Advance at most 1000 ms,
1–32 assertions, 1024 retained observations. The entire recipe validates before
execution. A runtime/frame-bound error returns **inconclusive** for all assertions
and retains the original observed prefix plus the number of completed operations;
it never proves absence in an unfinished window. Zero matching frames in a
completed window is an actual count, distinct from incomplete evidence.

CLI and MCP use the same application operation:

```text
cargo run -p cansim-automation --example configured-scenario -- validate examples/scenarios/missing-door.scenario.json
cargo run -p cansim-automation --example configured-scenario -- run examples/scenarios/missing-door.scenario.json
```

The CLI prints JSON; redirect it to a caller-selected file to keep evidence.
A successful process exit means a report was produced, not that assertions pass.
MCP uses `cansim_scenario_validate` or `cansim_scenario_run` with `{document}`.
Validation returns the exact document for client-owned saving/export; native file
pickers are a convenience, not a requirement for authorship. Run needs virtual
control, including when attached; it neither advances nor replaces the live owner.
MCP accepts no file paths. Whole encoded requests must also fit 65536 bytes.

Preserve the recipe file alongside its report. Reports include scenario/definition
digests, selected-source
implementation identity, checks and the original trace. To keep maximum reports
within the API envelope, `observations` are column-labelled arrays:
`[sequence, time_ns, source_index, can_id, data]`; `sources[source_index]` resolves
the configured node. No rows are discarded or renumbered. Assertion first/last
sequence references point into that trace; filter using the recipe to find all
matches. Time is logical virtual time, not CAN wire timing. The implementation
identity hashes selected scenario/engine/lock source and dependency lock, not
all sources, compiler options or executable bytes. Native rendering, arbitrary
models, continuous capture and physical reproduction remain separate acceptance.
