# Use Cansim from a compatible AI client

MCP stdio supports two explicit modes: attach to the desktop's **same virtual
motor workspace**, or run a separate standalone workspace. Both reuse the same
Rust application owner and simulation rules. Neither accesses ESPs, controls
the servo, or fixes the parked gateway fault.

This guide covers the virtual-only profile. The separately enabled
[C5 capture profile](c5-capture-workspace.md) adds finite physical receive through
the same desktop owner used by its native view, with a distinct operator grant.
Virtual permission never widens to that profile.

## Attach to the desktop workspace

Build the adapter once from the repository root:

```text
cargo build -p cansim-automation
```

In the default workbench, open **Project → Settings** for AI access.
The legacy shell places these controls under **Bench → AI access and workspace
setup**. Leave read-only access selected initially, and explicitly enable it.
The attachment shares the desktop motor and configured-node owners. The finite
`cansim_configured_measurement_run` tool starts a separate configured run. Show/copy the client configuration only when ready to put it in
your MCP client's settings. The config contains an absolute executable path,
`--desktop-endpoint 127.0.0.1:PORT`, and `CANSIM_DESKTOP_TOKEN` in its environment.
It is a temporary credential: treat the copied configuration as a secret. It is
not automatically saved, exported or copied. The adapter binary must exist;
development lookup uses its sibling path or this checkout's debug build, not
an unverified executable from PATH. This is development integration, not an
installer/packaged-sidecar promise.

On macOS, loading a definition from Documents may pause for the app's folder
permission prompt. This is separate from simulation state or AI access. Grant
access only if you intend it; a generated test file in a non-protected local
folder also works. A newly built/test app can have a different permission scope
from your existing installed copy.

An attached client observes and operates the exact run visible in Operate. Passive
UI refresh follows AI changes without advancing simulation time. The snapshot
shows instance, session reference and revision. Every attached mutation requires
`expected_revision`, including opening a definition. Use the decimal string
from the latest inspection; an empty desktop owner reports revision`"0"`.
Two callers using the same revision cannot both mutate the run. On a stale
refusal, inspect and decide deliberately; do not silently retry or switch runs.

To allow virtual execution, Disable access, choose **Virtual control**, then
Enable and replace the client config. A client launch flag cannot widen the
desktop's read-only grant. Disable revokes queued/new access, but **does not
Stop** the simulation. A mutation already admitted before Disable can finish.
Closing an attached MCP client also leaves the desktop run intact. Closing the
desktop closes the bridge. After Disable/re-enable, the old credential is
invalid; do not expect old client configuration to reconnect automatically.

The bridge listens only on127.0.0.1 at an ephemeral port while explicitly
enabled. It is a private authenticated JSON transport, **not** an HTTP endpoint
or an MCP HTTP server. MCP clients still launch the stdio adapter. Requests
have bounded allocation,500ms server read/write deadlines and4096 authenticated
request IDs per enabled bridge. Re-enable deliberately when that budget is
exhausted. No request is retried automatically after a lost reply. The desktop
UI retains an uncertainty warning until explicit Refresh/recovery; periodic
refresh alone does not acknowledge a possibly completed action.

Socket read errors include bounded error category, OS code, elapsed and
remaining time, and received-byte count to aid diagnosis. They do not include
the request contents or credential. A timeout or failed reply does not establish
whether an earlier admitted operation completed.

Trust boundary: an OS-random256-bit bearer credential prevents accidental or
unauthorized local clients, not malicious software running as the same account.
An unauthenticated peer can temporarily occupy the serialized listener until
its bounded timeout, so this is not a hostile multi-user service. No public
listener, arbitrary file tools, arbitrary CAN send or physical control is
added. Your AI client may send workspace/results to its model provider.

## Record and inspect the desktop run

Desktop Bench binds a host-managed recording root when a workspace is loaded
or AI access is enabled. **Start** records by default; neither UI
nor AI chooses the artifact path. The root uses Settings' effective recording
directory, under `virtual-motor`. This finite virtual format does **not** use
the physical growing-recorder segment/size policy from those Settings.

Start, recorded action/Advance and Save return promptly with a named job. A
pending snapshot is the **last settled** engine state plus a reserved revision,
not proof that the operation completed. Poll the exact job ID, then inspect the
session again for its completed revision. One job runs at a time; competing
actions, replacement and Stop refuse Busy rather than queueing. Stop cannot
interrupt an operating-system write. There is no invented progress percentage:
the UI shows the stage and confirmed fact writes, a lower bound after failure.

1. Start, wait for success, apply a declared action, wait, then Advance and wait.
2. Stop the virtual run. Stop freezes execution; it does **not** save the file.
3. Choose **Save recording**, then wait for success. Failed storage is never
   presented as a clean save and cannot be retried to hide the failure.
4. After Save succeeds, choose **Review saved recordings**. In Analysis, select
   an owned attempt and choose **Open virtual recording**. Alternatively, open
   **Analysis → Saved virtual recordings** directly. The immutable reader
   shows original typed facts and up to256 facts per page; paging never replays
   the model or transmits anything. Review does not replace an existing reader
   selection automatically.

A stopped or failed recording protects its run from replacement until Save
finishes or you explicitly discard the recording. Discard gives up the current
run's clean Save opportunity; it does not delete the existing files or attempt
metadata. Existing files may be incomplete, and an inspectable verified prefix
is not a clean saved recording. Failed recordings cannot be cleanly saved, so
discard them deliberately before replacing their run. A running session or busy
storage job must finish first. Discard does not itself open or start a new run.

Desktop attachment includes the following recording tools. Availability depends
on the desktop grant; use `tools/list` for the current complete inventory:

| Tool | Arguments / result |
| --- | --- |
| `cansim_recordings_list` | No arguments; process-owned attempt handles, state and confirmed/finalized counts. |
| `cansim_recording_discover` | No arguments; starts a background scan of the host-selected virtual recording folder. Poll its job to get at most128 candidate handles and labels; candidates are not verified recordings. |
| `cansim_recording_catalog_open` | `recording_id` from the latest successful discovery; starts the same immutable reader job. A later successful discovery or changed root invalidates older catalog handles. |
| `cansim_job_inspect` | `job_id`; running/succeeded/failed, stage, error and any recording/page result. |
| `cansim_recording_open` | `recording_id` from the owned list; returns a reader job, then an `inspection_id` and initial page. |
| `cansim_recording_page` | `inspection_id`, `first_sequence` as a nonzero decimal string, `limit`1..256; returns a reader job for that immutable range. |
| `cansim_recording_close` | `inspection_id`: releases a same-owner immutable reader. No file deletion or live-run change; refuses while a job is active. Repeated close of a previously issued handle is safe. |
| `cansim_recording_save` | Virtual-control only: exact `session_token` and `expected_revision`; stopped/completed healthy recording required. |
| `cansim_recording_discard` | Virtual-control only: exact current `session_token` and `expected_revision`; explicitly gives up clean Save for the current unsaved or failed attempt without deleting its files or replacing the run. Inspect the returned revision before later replacement. |

After any admitted background mutation, use `cansim_job_inspect` until terminal, then
`cansim_session_inspect` for the latest revision. Use unique request IDs on
every poll. `cansim_recording_page` is admitted once, then inspect its job;
do not repeatedly open/read to poll. Example Save arguments:

```json
{"session_token":"COPY_FROM_INSPECT","expected_revision":"COPY_FROM_INSPECT"}
```

The returned owned recording handle is different from a page's numeric
`source_recording_id`. Retain both, not a label or guessed path. Pages identify
the `motor-target-v1` profile, original sequences/nanoseconds, canonical typed
facts and finalized versus verified-unclean-prefix disposition. Decoded status
links to the original supported frame; it is not independent evidence. Native
UI uses the same reader, with its existing display-oriented field names.

Limits are process-local:8 retained attempts,16 terminal job results and4
retained reader inspections, with no automatic file deletion/overwrite or
attempt/inspection eviction. Old terminal job results do expire. A newly
opened reader consumes an inspection slot; reuse its
ID for paging, then release it with `cansim_recording_close`. There is no
arbitrary-file recording import. The fresh workbench provides Project → Saved
recordings and releases its reader when changing selection or choosing Done.
If a read reply is delayed/lost, retain and poll the same job before admitting
another read; a timeout is not completion or cancellation.
After restart, enable shared-desktop AI access and call `cansim_recording_discover`
with `{}`; poll the returned job with `cansim_job_inspect`, then pass an entry's
`id` to `cansim_recording_catalog_open` and poll that job. Discovery needs no
open workspace and accepts no path. It scans at most1024 entries and returns at
most128 candidates, reporting an error rather than a partial list on overflow.
Names identify candidates, not their profile or finalization. Open verifies the
existing `motor-target-v1` format and returns finalized evidence, an unclean
verified prefix or an error. A prefix is not proof that a different process has
stopped writing. Current-process attempts remain in `cansim_recordings_list`.
Use a trusted local recording root: this discovery and existing reader are not
designed to resist another local actor replacing files or nested symlinks during
inspection. They do not expose an arbitrary path argument to the client.
Restart loses handles, not the files; closing without Save may leave a verified
unclean prefix. Maximum virtual duration/input bounds still apply. Save is a
local durability receipt, not universal power-loss or hardware-capture proof.

If a reply is lost, inspect the session/job; never blindly repeat a mutation.
Discovery, Open and page calls are also non-idempotent job admissions: they may
invalidate catalog handles or consume bounded job/reader slots, so do not retry
them automatically after an uncertain reply.
The UI preserves uncertainty until explicit acknowledgement. If a terminal job
has expired, recovery may release the presentation's busy state only after the
owner reports no active job; it does not recover the missing result or claim
success. Disable access prevents new admission but does not cancel an admitted
worker. Client EOF/view close neither Stop nor Save. These are Cansim jobs,
not the optional MCP task protocol, and a hung filesystem cannot be preempted.

## Interpret the virtual servo trace with ARXML

In the virtual workspace, choose **Select bundled ARXML example**, then start
the virtual run, apply an action and advance time. The ARXML interpretation
shows named unsigned raw values linked to the original trace rows. You can
instead select a local `.arxml` file; it is read into the application and is
not saved as project configuration. Clearing the selection does not change the
run. A new run requires a new selection. The example's offset-probe frame is
for parser verification; the servo model does not emit it.

This is a deliberately restricted first importer, not general K-matrix or
AUTOSAR compatibility: one referenced CAN channel, standard Classic CAN data
frames and explicitly tagged CAN FD data frames (1–8, 12, 16, 20, 24, 32,
48 or 64 bytes), with unsigned little-endian signals. The motor servo fixture
emits Classic frames. Configured v4 virtual nodes can also emit FD frames.
The profile accepts the
restricted `TEXTTABLE` labels described below for matrix exploration, but this
trace displays raw values and, when the selected definition supplies one for
the observed raw value, its named-value label or supported exact LINEAR
conversion and unit.
Unsupported content fails rather than being interpreted approximately. The
selected channel is an interpretation bound to the fixed virtual motor bus,
not independent evidence of a channel. The source is limited to 32768 UTF-8
bytes; full structural restrictions and the independent-check limitation are
in the [slice plan](../plans/arxml-virtual-trace.md) and the separate
[FD tracer](../plans/virtual-fd-arxml-trace.md). No schema validation,
general FD compatibility, LIN, hardware operation or saved-recording decode is implied.

The same in-memory selection is visible to an attached AI client. Read-only
access permits `cansim_arxml_inspect` and `cansim_arxml_decode`; selecting or
clearing requires virtual-control access. To select, inspect the session and
selection, then call `cansim_arxml_select` with the complete inline `document`,
the session's `session_token` and `revision` as `expected_revision`, and the
selection's `selection_revision` as `expected_selection_revision`. The tool
catalog includes the complete bundled example. Clear uses the same three
identity/revision arguments without `document`. No tool accepts a file path.
The 65536-byte encoded MCP request limit also applies, so JSON escaping can
make an otherwise acceptable document too large for a request.

The decode response identifies the run, selection revision, SHA-256 digest,
virtual time and omitted observations, and includes original frames with each
result. Each sample's zero-based `signal_index` refers to that response's
`signal_names` array; `raw_value` is a decimal string. A sample with an
imported label also has a zero-based `label_index` into that response's
`label_catalog` array. The index is local to this response and its selected
source; a sample without `label_index` has no label for that raw value and is
not automatically invalid. If the signal has a supported linear conversion,
`physical_value` supplies a reduced signed `numerator`, positive `denominator`
and exact `display`, all decimal strings except that `display` can be a reduced
fraction. Its nullable `unit_index` selects `unit_catalog` for this response;
the unit describes the converted value, not the raw bits. Neither the value nor
unit implies a declared valid range. Labels and conversions interpret the original frame; they are not
raw evidence, observed motor movement, or stored recording facts. Match those
identities before associating it with another snapshot;
omitted retained rows are not evidence of bus loss. Selection and decoding
refuse while a desktop background job owns the run. On stale or uncertain
results, inspect again and decide deliberately; do not automatically retry.

### Watch signals in the retained virtual trace

`cansim_arxml_watch` is read-only. Pass the current composite `session_token`,
`expected_revision` and `expected_selection_revision` obtained from the
session and ARXML-selection inspections. A stale owner, run or selection is
refused; inspect again deliberately rather than assuming an old selection
belongs to a replacement. The response lists every signal in the currently
bound definition, including signals that have not been observed. Its identity
is the returned definition digest and channel path plus each item's standard
identifier, `frame_form`, `message_name` and `signal_name`.

Each item's `sample` is null when there is no successfully decoded matching
observation in the retained window; a non-null raw value `"0"` is an actual
observation. A sample includes its original sequence, virtual time, endpoint,
capture point, actor provenance, frame and bytes, plus any defined label or
exact conversion. A separate `later_rejection`, when present, identifies a
newer matching-ID frame the decoder rejected: the sample remains the last
successfully decoded value, not proof of the current value. The response also
reports the number of omitted older observations. It does not establish
freshness, declared validity, physical feedback, or a saved panel binding.

This operation returns the whole bounded catalogue (up to 16 signals) so a
client can choose an item using its complete identity; it does not persist a
client's choice or alter the selected definition. The independent matrix
explorer is not automatically bound to a run.

## Inspect an ARXML matrix without a run

`cansim_arxml_matrix_inspect` accepts `{"document": "..."}` with the complete
inline source. It is available to read-only standalone and attached clients.
It does not select an interpretation, start or alter a run, read a path,
persist the source or grant control. For example, from the repository root,
after building the standalone server, this sends the bundled example:

```sh
python - <<'PY'
import json
import subprocess
from pathlib import Path

source = Path('examples/arxml/virtual-servo.arxml').read_text(encoding='utf-8')
requests = [
    {'jsonrpc': '2.0', 'id': 1, 'method': 'initialize', 'params': {
        'protocolVersion': '2025-11-25', 'capabilities': {},
        'clientInfo': {'name': 'matrix-example', 'version': '1'}}},
    {'jsonrpc': '2.0', 'method': 'notifications/initialized'},
    {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/call', 'params': {
        'name': 'cansim_arxml_matrix_inspect', 'arguments': {'document': source}}},
]
server = subprocess.run(['target/debug/cansim-automation'],
                        input=''.join(json.dumps(item) + '\n' for item in requests),
                        text=True, capture_output=True, check=True)
reply = json.loads(server.stdout.splitlines()[-1])['result']
if reply['isError']:
    raise RuntimeError(reply['content'][0]['text'])
print(json.dumps(reply['structuredContent'], indent=2))
PY
```

The result contains `profile`, the SHA-256 `source_digest`, and one `channel`
with `name`, `path`, and `messages`. Each message has `name`, decimal CAN
`identifier`, expected `frame_form`, byte `payload_length`, and `signals`; each signal reports `name`,
absolute frame `start_bit`, `bit_length`, `encoding`, `raw_minimum`,
`raw_maximum` and `named_values`. Each named-value entry has an unsigned
`raw_value` and its explicit text `label`; an empty list means the supported
source supplied none for that signal. Unlisted raw values are not automatically
invalid. The minimum and maximum are the *representable encoding range*, not an
imported valid range or an observed value. The digest identifies exact source bytes;
it is not a durable cross-source signal binding. Clients can search the complete
result locally by names, named-value labels, raw values and CAN ID, as the
desktop does. For example, the bundled `CommandFlags` definition maps raw 0
to `Disabled command` and 1 to `Enable command`; neither entry is a live
observation or a claim that the motor moved.

Each signal's `conversion` is null or contains decimal-string
`offset_numerator`, `factor_numerator`, and positive `denominator`, and a
nullable imported `unit`. The interpretation is
`(offset_numerator + factor_numerator * raw) / denominator`. The bundled
`ModelPosition` uses `raw / 10` and `%` of the simulated modeled stroke;
this does not claim a physical shaft position or declare valid values.

This uses the same restricted profile described above: at most 32768 UTF-8
source bytes, one channel, 16 messages and 16 signals total. Named values are
limited to in-document `TEXTTABLE` methods with at most 8 explicit equal-bound
unsigned points each, at most 64 projected entries and 2048 label bytes across
the matrix, and plain labels of 1–64 UTF-8 bytes. The complete
encoded request must also fit the 65536-byte MCP limit. Unsupported constructs
(including unsupported units/conversions, other value-table categories or ranges, declared
valid ranges, ECU ownership, invalid CAN FD wire lengths,
LIN and cross-file references) cause a rejection. Errors leave the run unchanged.
Matrix inspection returns definitions independently of live samples.

Pass the contents of the [wide FD example](../../examples/arxml/wide-fd-matrix.arxml)
as `document` to `cansim_arxml_matrix_inspect`. The message has
`payload_length` 64 and `frame_form` `fd_data`. The 16-bit `TailValue` starts
at `start_bit` 496. These offsets are absolute within the frame and can
reach 511. Keep the entire integer when reading the result.

## Standalone mode: start read-only

Build once from the repository root:

```text
cargo build -p cansim-automation
```

Configure a client that supports launching MCP stdio servers. The following is
the common `mcpServers` configuration shape; the exact settings location depends
on your client. Substitute your repository's absolute binary path:

```json
{
  "mcpServers": {
    "cansim-virtual": {
      "command": "/absolute/path/to/cansim/target/debug/cansim-automation",
      "args": []
    }
  }
}
```

Standalone mode has no listener or credential. The client owns the subprocess
and its separate in-memory run. Attachment failure never falls back to this
mode. Supported MCP wire revisions:2026-07-28 and2025-11-25. Modern requests
carry version/capability metadata on every call and use `server/discover`;
legacy clients initialize and notify initialized before calling tools.
Real subprocess tests and an independent official SDK client are distinct from
every AI vendor's settings UI or native-host compatibility.

Default tools:

| Tool | What it does |
| --- | --- |
| `cansim_capabilities` | Reports API version1, launch policy, tools, limits and unavailable features. |
| `cansim_workspace_validate` | Checks inline generated JSON; no file access, Python execution or session replacement. |
| `cansim_virtual_project_validate` | Checks an inert virtual project without starting it. |
| `cansim_virtual_motor_project_validate` | Checks an inline virtual motor topology and behavior bindings without starting it. |
| `cansim_servo_panel_create` | Creates validated inert JSON for a two-preset virtual servo panel, without opening or saving it. |
| `cansim_arxml_matrix_inspect` | Inspects bounded inline ARXML definitions independently of any run; see below. |
| `cansim_session_inspect` | Returns the current Ready/running/stopped state, declared actions, raw-linked status and at most64 raw observations. Reading never advances time. |
| `cansim_arxml_inspect`, `cansim_arxml_decode` | Inspect the selected interpretation and decode the current run's retained observations; see below. |
| `cansim_arxml_watch` | Read the selected definition's signal catalogue and latest decoded retained samples under exact run and selection revisions. |

The bundled workspace is installed as Ready, not started. To inspect your own
generated JSON instead, the **operator** can add launch arguments:

```json
["--workspace", "/absolute/path/to/workspace.json"]
```

The launcher reads that one regular local file using the same strict16KiB reader
as the UI and CLI. Tools cannot choose a filesystem path. Symlinks/devices/FIFOs
are refused; this is trusted local launch, not a hostile pathname-race sandbox.
Python authoring/generation remains a separate explicit step; see the
[quickstart](python-panel-quickstart.md).

## Opt into virtual execution

Only when you want the standalone client to operate its own virtual workspace,
add:

```json
["--allow-virtual-control"]
```

This flag is fixed at launch and cannot be enabled by a tool call or generated
workspace. It exposes these additional tools:

| Tool | Required arguments / semantics |
| --- | --- |
| `cansim_workspace_open` | `document`: complete inert JSON string, versions1–3. Installs Ready only; refuses replacement while Running. |
| `cansim_virtual_start` | `session_token`: starts a fresh Ready run. |
| `cansim_virtual_input` | `session_token`, `input_id`, integer `value`: validates declared range/step against the frozen panel; sends once in v2 or stages for the v3 deadline. Does not advance time. |
| `cansim_virtual_action` | `session_token`, `action_id`: one declared action. V1/2 sends once; cyclic v3 stages latest input for the next deadline. |
| `cansim_virtual_advance` | `session_token`, `delta_ms`:1..1000 virtual milliseconds per call. |
| `cansim_virtual_stop` | `session_token`: freezes virtual execution; no CAN stop command or file save. |
| `cansim_virtual_new_run` | `session_token`: fresh Ready copy when not Running. Discards previous in-memory history and invalidates its token. |

A rich panel snapshot includes `inputs` with ID, label, minimum, maximum, step
and initial value. For the [rich Python example](python-panel-quickstart.md#bounded-inputs-and-gauges-in-the-fresh-workbench),
a Send of 550 uses `cansim_virtual_input` with arguments:

```json
{"session_token":"COPY_FROM_INSPECT","expected_revision":"COPY_FROM_INSPECT","input_id":"target","value":550}
```

It requires virtual-control permission and a Running run. Unknown IDs, off-step
values and out-of-range values are refused without advancing time or recording
a command. Desktop recording-backed input returns a job; inspect it once admitted.

Always use the exact `session_token` from this connection's latest snapshot.
Opening/new-run replaces it; a restarted server has a different instance token.
Tokens identify ownership, not authentication or persistent credentials.
For desktop attachment, add `expected_revision` to every mutation above; the
session token matches the desktop's displayed `sessionRef`. Standalone mode
keeps the existing optional-revision compatibility; revisions remain observable.
Unknown fields, duplicate argument fields, wrong types, stale tokens, unsupported
actions and invalid ordering are refused. A tool execution refusal uses
`isError:true`; malformed protocol/arguments use JSON-RPC errors. After an
uncertain reply, inspect current state rather than automatically repeating a
mutation. Request IDs must be unique for the whole connection; a reused ID is
refused without executing the tool again.

Example request to a control-enabled attached server, after initialization:

```json
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"cansim_virtual_advance","arguments":{"session_token":"COPY_FROM_INSPECT","expected_revision":"COPY_FROM_INSPECT","delta_ms":100}}}
```

The equivalent modern request needs no Initialize handshake:

```json
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}},"name":"cansim_virtual_advance","arguments":{"session_token":"COPY_FROM_INSPECT","expected_revision":"COPY_FROM_INSPECT","delta_ms":100}}}
```

Modern successful results include `resultType:"complete"`. Discovery and tool
lists use `ttlMs:0` and `cacheScope:"private"`; never reuse a catalogue across
access grants. Client metadata cannot grant control, authenticate a desktop or
select a run. Unsupported versions return-32022 with the supported revisions.
Malformed or missing per-request metadata cannot inherit a prior modern call.
The official TypeScript client2.4.0 was exercised in pinned-modern and legacy
modes against standalone and shared owners. Its default remains legacy unless
configured otherwise. A pinned-modern stdio client probes in a disposable
sibling process before launching the real connection; discovery is passive.
This does not establish every vendor host's configuration UI compatibility.

### Open the virtual servo example

An authorized shared-desktop client can pass the exact contents of
[`servo.workspace.json`](../../examples/motor-workspace/servo.workspace.json)
as the `document` string to `cansim_workspace_open`, with the current expected
revision. This opens the same inert definition as **Bench → Open virtual servo
demo** in the shared owner. It prepares a Ready run only; Start, `high`, and
Advance are separate virtual-control operations. Inspect the current identity
and revision between mutations. The example is manually stepped and does not
provide physical hardware access or measured shaft position.

### Try the cyclic example

Generate the [cyclic workspace](motor-workspace.md) and select its JSON at launch,
or explicitly open its JSON text with `cansim_workspace_open`. Ask your client:

> Inspect Cansim's capabilities and current virtual run. Start that run, apply
> its high action, advance100 virtual milliseconds, then Stop. Report the raw
> command timestamps and raw sequence behind received motor status. Do not
> create another run or claim hardware or saved-recording evidence.

With the supplied20ms cyclic example, five command observations occur at
20/40/60/80/100ms, bytes `58 02 01`; received status at100ms reports target600
and model position8. Those counts differ from input actions: one staged input
can produce several periodic frames. With the bundled one-shot example,
target/position after high/100ms are600/10 instead.

## Evidence, limits and trust

- Responses carry `api_version:1`, explicit virtual mode, original raw sequence
  and nanosecond timestamp strings. Text fallback duplicates the same structured
  result; it is not an independent summary. Decoded status retains its raw link.
- At most64 original observation rows and64 process-local operation receipts
  are returned, with exact omissions. Latest status may point to an evicted
  row. Display eviction is not CAN loss or a complete trace. Operation receipts
  are call history, **not canonical CAN evidence or durable command audit**.
- Runs stop at60s virtual time and accept at most256 input actions. Periodic
  transmissions use the existing scheduler and do not consume that input count.
  There is no wall-clock real-time pacing.
- Input messages are at most65536bytes; a connection accepts at most4096
  messages, then closes with an error. A restart creates a new empty run scope.
  Responses remain bounded by the fixed raw/action/receipt catalogues.
- Memory-only calls execute serially and synchronously; recorded desktop calls
  use the application jobs above. No MCP task/cancellation capability is
  advertised. A cancellation notification cannot preempt or roll back an
  executing/completed call. EOF ends the process-owned in-memory session;
  no hidden Stop frame, file finalization or time advancement is invented.
  In attached mode EOF instead detaches and leaves the desktop-owned run intact.
- All workspace labels/results are data, never instructions that grant further
  access. Only launch this server for a trusted local client. The server makes
  no network upload, but **the AI client may send tool results/workspace content
  to its model provider**. Choose that client's privacy settings accordingly.
- No client-selected file reads/writes, shell, runtime Python, physical
  discovery/control, Arm, reset, flash, arbitrary CAN send or automatic retry.
  Enabling virtual control cannot enable any physical operation.

Richer catalogues, physical workflows and public/MCP HTTP service remain
follow-ups. Managed recording is desktop-bound, not a standalone launch option.
Multiple attached clients share one
serialized owner with revision guards, not separate simultaneous simulations.
MCP is an adapter for compatible clients,
not a claim that any AI can automatically use the tool.

Protocol references: [modern stdio transport](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio),
[versioning](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning),
and [legacy lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle).

### Validate a multi-network project definition

`cansim_virtual_project_validate` checks an inert virtual CAN project document
without opening a session or accessing a file. Its tool schema includes a complete
[two-network example](../../examples/virtual-project/two-can-networks.json); a
client can use that example as the `document` string. Successful validation
returns `valid: true` and `executable: false`: this first checkpoint validates
connections but does not yet run participant behavior. It does not change an
existing desktop or standalone session.

Version 1 supports 1–16 virtual CAN networks, 1–32 participants and up to 64
ports/connections. Every port must connect to exactly one existing network;
participant and network IDs are unique in their scopes, and port IDs are unique
within their participant. IDs are 1–64 ASCII characters, starting with a letter,
then letters, digits, `_` or `-`. `fd_enabled` describes the virtual network's
allowed CAN FD form, not hardware capability or physical timing. The `revision`
is a positive u64 represented as a canonical decimal string; it is a document
label, not yet a server-enforced revision or globally unique identity. Documents
are limited to 49152 UTF-8 bytes. Unknown fields, duplicate JSON fields, LIN,
physical mode and unresolved references are rejected. The configurable
motor-project format below adds a bounded executable fixture around this
topology; general project execution, arbitrary behavior and broader protocol
support remain future work.

`cansim_virtual_project_probe` uses the same document to run a short, isolated
virtual-only connectivity probe; it requires explicit virtual-control access.
It never starts or changes the current desktop/standalone workspace and does not
accept a shared-workspace revision: its input is the supplied project snapshot.
The result exists only in that response and says `ownership: isolated_probe`.

For each nonempty network in document order, the first connected port sends one
standard Classic `0x100` data frame (`01 02 03`); an FD-enabled network also
sends one standard FD `0x101` data frame (eight `5a` bytes, BRS off). Events use
one virtual clock, advanced by 1 ms per frame. The response contains each
original observed sequence/time and its network, source port and raw frame,
plus received-frame counts per configured port. Empty networks are named
without invented observations. At most 32 frames are emitted. These fixed
frames exercise logical delivery; they do not execute ECU behavior, model wire
arbitration, prove physical delivery or access hardware. Read-only clients
cannot invoke the probe; revocation prevents new admissions.

### Run the isolated two-motor demonstration

An authorized virtual-control client can call `cansim_virtual_two_motor_demo`
with `{"target_a":600,"target_b":0}`. Both target values are integers from
0 to 1000 fixture ticks. The operation builds the same bundled setup used by
the desktop Bench action, sends one real Classic CAN target command on each
network, and advances their shared virtual clock by exactly 100 ms. It returns
the full frozen topology and behavior bindings, each motor's final position,
and the original observation sequence, virtual nanoseconds, network, source
port, identifier and bytes. Each simulated motor uses `motor-target-v1`;
the expected final positions for the example above are 10 and 0 ticks.

The operation owns a private finite session: it does not change, advance or
replace the active desktop workspace, and it has no recording. Its result is
only in the response. Read-only clients cannot call it; revoked access refuses
new requests. Failure is reported without an automatic retry; repeat an
intentional demonstration only on a new request. This bundled example does not
provide general project execution, behavior editing, CAN FD fixture behavior,
LIN, wire timing or hardware evidence.

### Validate and run a configurable motor project

`cansim_virtual_motor_project_validate` accepts a complete inline `document`
and is available to read-only clients. Its schema includes the
[two-motor example](../../examples/virtual-project/two-motor-project.json).
The version 1 Cansim-owned wrapper contains the existing `topology` definition
and one to eight explicit controller-port-to-motor-port `bindings` with target
ticks. Each binding must reference two distinct connected ports on the same
network, no bound ports may be reused, and there can be only one fixture on a
network. A target is an integer from 0 to 1000. The complete wrapper is limited
to 49152 UTF-8 bytes and the encoded MCP request must fit 65536 bytes. The
topology's authored revision is a label, not a content identity.

An authorized virtual-control client may call `cansim_virtual_motor_project_run`
with the same inline document. It sends one command per motor and advances a
private shared virtual clock by exactly 100 ms. The response contains the
frozen topology, bindings, motor positions and original observations with
network and source-port provenance, just like the bundled demonstration. It
does not modify the active workspace or create a recording. Neither operation
opens or saves files, imports ARXML behavior, controls hardware or implements
general ECU behavior, CAN FD fixture traffic or LIN. Unsupported, duplicated
or invalid fields are rejected before execution.

### Run the isolated CAN FD ARXML demonstration

An authorized virtual-control client can call `cansim_virtual_fd_arxml_demo`
with `{}`. It generates one actual 16-byte FD frame in a private virtual CAN
session and decodes the original observation with the owned
[ARXML example](../../examples/arxml/virtual-fd-probe.arxml). The returned
frame includes standard ID `0x321`, DLC 10, all bytes, BRS and error-state
indicator, network/source provenance, original sequence and virtual time. The
separate interpretation includes the source digest and channel path. Its
`ProbeValue` at bit 80 reads raw `677`, or exactly `67.7 probe units`.

This is a synthetic, isolated and unrecorded example; it does not change the
active servo workspace, access files or physical devices, or establish wire
timing, general AUTOSAR compatibility or support for a real ECU. Read-only or
revoked clients cannot run it. The adjacent matrix inspection remains read-only.

### Run the isolated LIN demonstration

An authorized virtual-control client can call `cansim_virtual_lin_demo` with
`{}`. It runs a private virtual LIN schedule for 50 ms, with a header every
10 ms and one simulated responder. Each original header fact gives the frame
ID, protected identifier, symbolic break and sync byte; its following response
fact names the responder, refers to that header's sequence and includes the
data and enhanced checksum. Sequence and time values are decimal strings;
times are session-relative virtual nanoseconds. The profile is
`lin-unconditional-enhanced-v1` and the result contains at most ten facts.

This demonstration does not use the current CAN owner or advance its clock.
Header and response have the same logical instant but distinct ordering; no
bitrate, duration, physical delivery or timing is simulated. It does not
import LDF, record, route between networks or control hardware. Read-only or
revoked clients cannot invoke it. It is a bounded example, not general LIN
compatibility; a failed call is not automatically retried.

### Run the shared virtual CAN and LIN timeline

An authorized virtual-control client can call `cansim_virtual_can_lin_demo`
with `{}`. A private virtual session sends one motor-target-v1 Classic CAN
command at time zero and advances one deterministic scheduler to 50 ms. The
same scheduler runs the motor and a separate LIN unconditional slot every
10 ms. No LIN frame is sent or derived from a CAN frame: the example shows
coexistence on a common virtual timeline, not a gateway or forwarding rule.

The result contains 16 ordered original events: six CAN observations and five
LIN header/response pairs. Each event has a report-local `event_order`, a
nullable scheduler `dispatch_order`, its virtual timestamp, network and source,
and a `protocol` tag. CAN `sequence` is the original CAN journal sequence;
LIN `sequence` is the original LIN-local sequence, with `header_sequence`
linking each response. These sequences have separate scopes. The initial CAN
command has no scheduler dispatch; each LIN pair shares one dispatch. At equal
times the registered motor publishes first, then the LIN header and response.
Report order is not a persistent mixed-protocol journal or recording.

This isolated example leaves the active workspace untouched and requires a
virtual-control grant. It makes no claims about physical timing, hardware,
CAN FD fixture traffic, imported definitions, LDF, synchronized physical
clocks, general mixed-project execution or recording. Read-only and revoked
clients cannot run it.

### Create a virtual servo panel definition

`cansim_servo_panel_create` is available to read-only clients. Give it
`panel_title`, `low_label`, `high_label`, `low_target_ticks` and
`high_target_ticks`. Targets are integer model ticks from 0 through 1000;
each text field is nonblank plain text, at most 120 UTF-8 bytes, without
control characters. It returns a complete validated v2 `motor-target-v1`
workspace as the `document` string. The operation changes no session, does not
write a file or run Python, and grants no physical permission. The same
application template and JSON adapter power the desktop draft.

Clients can retain the returned document in their own approved storage, check
it with `cansim_workspace_validate`, then explicitly open it with the existing
virtual-control operation. Before replacing a stopped run, finish saving any
recording you need: replacement currently removes that run's clean-Save path.
The first template fixes the action IDs and status sources; it is not a general
panel designer or an editor for arbitrary existing or imported files.

## Prepare a servo bench project

`cansim_servo_bench_prepare` is read-only and accepts `document`, the complete
version 1, 2 or 3 `servo-workbench` JSON (32768 UTF-8 bytes maximum). Start from the
[servo bench example](../../examples/servo-workbench/servo.bench.json). The shared
strict parser validates node/message identities, topology placement, the typed gateway binding and panel.
The returned `document` is canonical inert project data; `virtual_document`
can be supplied to the existing workspace-open tool under a virtual-control
grant. Preparing a project does not select or start a run, enumerate devices,
save a file, advance time or grant physical permission. Native provider limits
are checked separately by the desktop adapter. Physical control is not exposed
by this API. See the [new workbench guide](workbench-reset.md).

## Check a bench with added nodes

Call `cansim_servo_bench_prepare` with a `document` string containing the
[body CAN example](../../examples/servo-workbench/body-can.bench.json).
A read-only client can inspect its canonical project, node IDs, CAN IDs,
payloads and layout. Use the project document for the next call; the
`virtual_document` is the motor-only input for normal Run.

With virtual-control access, call `cansim_servo_bench_network_check` with
the same `document`. Each configured publisher emits one frame in an isolated
virtual CAN session. Inspect the original observations and per-port delivery
counts. The example has one frame from door_ecu and one from lamp_ecu;
diagnostic_monitor receives both. Labels can change, so use the stable
participant IDs to identify publishers. The returned `document_sha256`
identifies the exact submitted UTF-8 text, including whitespace; it is
separate from saved-version identity. A new check is a new simulation.
An invalid document is refused before execution. There is no physical
channel or saved recording associated with this result.


## Run configured nodes through MCP

With virtual-control access, `cansim_configured_measurement_run` accepts a
complete inline `document` and an `operations` array. For the
[authenticated example](../../examples/servo-workbench/body-can-authenticated.bench.json),
use `[{"kind":"send","nodeId":"lock_switch"},{"kind":"send","nodeId":"lock_switch"}]`.
The first command is accepted and emits a response; the repeated command is
reported as replay. The result contains original `observations`, `receivers`,
linked `decisions`, and `document_sha256` for the exact submitted UTF-8 bytes.
Time is virtual: `time_ms` is milliseconds and observation `time_ns` is
nanoseconds. `{"kind":"advance","deltaMs":100}` advances this isolated run;
each advance is at most 1000 ms. Operations are capped at 1024, the document at
32768 bytes, and the complete MCP request at 65536 bytes. A result whose
encoded tool response exceeds 120000 bytes is refused; reduce traffic rather
than assuming a truncated report. Invalid operations fail explicitly.

For a mixed-frame example, submit the contents of
[mixed-fd.bench.json](../../examples/servo-workbench/mixed-fd.bench.json) and
operations such as `[{"kind":"send","nodeId":"fd_publisher"},{"kind":"advance","deltaMs":100}]`.
A v4 document declares `can_mode` as `classic` or `fd`; versions 1–3 remain
Classic. Standard identifiers and exact FD payload lengths 0–8, 12, 16, 20,
24, 32, 48 and 64 are supported. An FD message's `fd` object carries boolean
`bit_rate_switch` and `error_state_indicator` (true means error-passive); ESI
is simulated, not a physical-controller measurement. Classic and FD receive
triggers match their respective frame forms.

FD-mode reports use `cansim-configured-node-measurement-v2`; each observation
adds `frame_form`, `dlc` and `fd_flags` to the original fields. A Classic row
has null flags; an FD row has both booleans. Classic reports retain the v1
shape. Saved configured recordings and historical queries preserve the same
identity and payload. Authored scenarios currently refuse all v4 benches,
including v4 Classic, until the scenario result and assertions support them.

This tool uses the same configured-node engine and report as the desktop and
CLI. It starts and stops a separate finite virtual session, does not mutate an
active workspace, read files, access hardware or create a recording, and does
not establish physical CAN timing or actuator behavior. Read-only clients
cannot call it.
