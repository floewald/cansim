# AI workflows in a packaged Cansim

The distribution needs the native app and its `cansim-automation` companion
executable. An MCP client launches that companion through stdio; no source
checkout, Python installation, provider-specific skill or AGENTS file is needed
for the built-in ticket examples. Shipping the desktop executable alone does not
install an MCP client or register its configuration automatically.

Use the installed absolute path in your client's MCP configuration:

```json
{"mcpServers":{"cansim":{"command":"/absolute/install/path/cansim-automation","args":[]}}}
```

The default is a separate read-only process. Explicitly allow isolated virtual
execution with `--allow-virtual-control` only when intended. To use the desktop's
same motor workspace instead, enable AI access in Project → Settings and use
the generated configuration and temporary credential. Standalone runs do not
attach to an already open desktop. See [connection and ownership details](virtual-ai-automation.md).

After MCP initialization, inspect `tools/list`, call `cansim_capabilities`, then
call `cansim_workflow_guide` with empty arguments. The versioned JSON is embedded
in the executable and contains:

- Offline Jira import/draft, with a complete Cansim-owned example response.
- Bounded failing/corrected ticket comparisons and a ready example call.
- Authored scenario validation/export/run with a complete editable recipe.
- Configured virtual bench validation/execution, with explicit input contracts.
- Attached configured-run inspect/start/operate/stop and original observation pages.
- Shared desktop motor recording lifecycle, job polling and reader release.

Each workflow lists required and missing tools, step order and stop conditions.
`available` means the tools are exposed by this connection; it does not prove
that a run is ready or that hardware access has been approved. The guide performs
no actions. Use the actual tool schemas for field types and limits, and inspect
current identity/revision before each mutation. A client chooses and performs
steps individually. A lost response requires inspection, never blind retries.

Examples are synthetic. Ticket prose does not execute or authorize commands.
A result draft is authored text, not a computed verdict or published Jira comment.
Inconclusive stays inconclusive, and virtual evidence does not establish a
physical fix. Live Jira import/publication is not installed in this profile.
Physical capture uses separate reviewed workspace grants and is outside these
example workflows. Guidance never enables grants, resets devices or arms a motor.

The guide and tools use the same application services as the native views.
Configured network execution offers two explicit routes. The existing
`cansim_configured_measurement_run` remains isolated. When desktop virtual AI
access is enabled, `cansim_configured_inspect` exposes the same configured Run
owner as the UI. Read-only clients can inspect/page; virtual-control clients can
start, operate and stop it. Shared motor recording remains a separate profile.

For an attached configured run, inspect first and copy its `scope` (instance and
decimal-string revision). Start uses `{scope, document}` with inline validated
bench JSON; operate uses `{scope, session_id, operation}`, where operation is
`{"kind":"send","nodeId":"lock_switch"}` or
`{"kind":"advance","deltaMs":100}`. Copy the new scope after each operation.
Stop uses `{scope, session_id}` and releases the active run; a terminal snapshot
remains visible until replacement. It is not a saved recording.

Inspect returns `current: null` before the first run, or a session and state;
`current.active` identifies the owned run, even when a frame bound stops its
engine (`state.running: false`). Explicit Stop releases that owner. Reports include the
latest 128 observations/decisions plus retained/omitted counts. While the run is
active, page with `{session_id, offset:0, limit:128}` for original observation
ranges. Offsets are observation indexes, not journal sequences. Stopped handles
cannot use live paging or mutate; save the terminal run for historical access.

Foreign/stale scope and simultaneous same-revision mutations refuse. An admitted
error consumes a revision because a bounded operation may retain partial facts.
After error or lost reply, inspect instead of retrying. Disable blocks further
AI admissions without stopping the run; client EOF also leaves it intact.
No client file paths, automatic Python execution or hardware access are added.
An AI-started inline bench has no portable ARXML/panel binding; joining a
native-started portable run preserves its existing bound signal projection.
Do not infer parity for unlisted workflows.

Verification includes real stdio discovery from a temporary directory outside
the repository, actual native/MCP import and regression examples, strict unknown
argument rejection, and unchanged desktop owner revision. This establishes the
bundled protocol workflow, not compatibility with every AI client or a signed
installer on every OS. Distribute the companion, editable example folders and
matching version information together; live account setup remains separate.

Configured recordings use explicit **Stop → Save recording → Recordings →
Configured runs**. Save stores the frozen definition and original bounded report;
it does not make the preceding live run crash-durable. Refresh lists candidates;
Open verifies them before showing immutable historical observations. The private
`.cscr` files live under the Settings recording directory's `configured-runs`
folder. Existing files are never overwritten.

For MCP, call `cansim_configured_archive_save` with the terminal `{scope,
session_id}`. Poll `cansim_configured_archive_job` with `{job_id}` until
`complete` or `failed`. Admission alone is not success. After restart, call
`cansim_configured_archive_list`, poll its job, then open a returned
`recording_id` with `cansim_configured_archive_open` and poll again.
Open results include the frozen document and latest 128 projected rows; use
`cansim_configured_archive_page` with `{job_id, field:"observations", offset:0,
limit:128}` and follow `next_offset`/`has_more` for every original row.
`field` also supports `decisions` and bound `signal_samples`. Offsets are array
indexes; observation times are original virtual nanoseconds.

For filtered observations, call `cansim_configured_archive_query` after Open is
complete. Substitute the exact Open job ID (not the latest List/Save job):

```json
{
  "job_id": "<completed-open-job-id>",
  "filter": {
    "source": "door_ecu",
    "can_id": 769,
    "from_ns": "0",
    "to_ns": "100000000"
  },
  "offset": 0,
  "limit": 128
}
```

This selects the Body CAN example's `0x301` door frames during the first 100 ms.
Every filter is optional; `{}` selects all observations. Filters combine with AND;
source is exact, CAN ID is standard Classic/FD data, and both time bounds are
inclusive. Time inputs and returned original sequence/time are unsigned decimal
strings, preserving u64 precision in JavaScript. Offset counts **matches**;
reuse the same Open ID/filter and pass `next_offset` while `has_more` is true.
`matched` counts all retained matches, `retained` counts the snapshot's original
observations. An empty result proves only no match in that retained snapshot.
Invalid ranges/limits and offsets beyond matches refuse; expired Open jobs need
an explicit reopen. Querying never reads the live source, rereads disk or replays
frames, and requires only read access. Disabling AI access rejects new queries.

In **Recordings → Configured runs**, Open shows the first bounded page. Enter a
Source, CAN ID (decimal or `0x`), or From/To nanoseconds and choose **Apply filters**.
Blank fields impose no restriction. **Previous/Next** page the matches. Editing a
filter clears the old result; a late reply cannot restore another selection.
There is no automatic retry after a refused query.

One file job runs at a time; 16 terminal receipts are retained. Expired jobs
refuse: explicitly reopen the recording ID. List/Open require read access; Save
requires virtual-control access. Disable fences new requests, but admitted
storage work can finish. Lost admission replies require inspecting the latest
`recording_job`, which may belong to another client; never silently replay Save.
Corrupt/truncated files and surviving publication markers refuse clean Open.
The 8 MiB snapshot bound and 1,024-frame source bound remain; file synchronization
and read-back are not a universal power-loss guarantee.


The configured bench workflow includes an embedded mixed Classic/FD example,
usable without a repository checkout. Version 4 explicitly sets `can_mode`;
FD rows retain exact bytes, frame form, DLC, BRS and ESI through shared runs and
saved-history queries. Use the current schema rather than inferring frame form
from payload length. The v4 profile has no physical binding or authored-scenario
execution. ESI is a simulated frame flag, not measured controller health.


## Check a colleague's local tool folder

The pilot readiness checker currently runs on macOS/Linux with Python 3.9+ and
standard libraries only. Windows process-tree cleanup is not implemented; the
checker refuses that platform before launching tools.
It checks the installed CLI and MCP executables from a temporary working folder,
so success does not depend on being inside this repository. Use the folder
containing `cansim-cli` and `cansim-automation`:

```sh
python3 Examples/servo-workbench/pilot_check.py --bin-dir /absolute/path/to/binaries
```

Default checks are read-only: executable launch, MCP negotiation/discovery,
capabilities, bundled workflow guide and denied virtual control. The JSON
receipt includes binary hashes, the MCP server's reported version and a manual
read-only client configuration. It never registers that configuration or adds
desktop credentials. Regenerate the command path if you move the installation.
A matching package version or hash receipt alone does not prove binary source
provenance, signing, clean-machine operation or support for every AI client.

Add `--virtual` to run the isolated rehearsal and embedded mixed CAN FD example.
This explicitly permits local virtual execution only; it does not attach to an
open desktop or grant physical access. Copy the checker, `rehearse.py` and its
example JSON together. The MCP executable itself requires neither Python nor a
source checkout; Python is only needed for this optional readiness checker.
Failure returns nonzero. Preserve its receipt for troubleshooting rather than
repeating physical Connect to diagnose an installation problem.
