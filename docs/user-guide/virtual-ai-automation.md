# Use Cansim from a compatible AI client

MCP stdio supports two explicit modes: attach to the desktop's **same virtual
motor workspace**, or run a separate standalone workspace. Both reuse the same
Rust application owner and simulation rules. Neither accesses ESPs, controls
the servo, or fixes the parked gateway fault.

## Attach to the desktop workspace

Build the adapter once from the repository root:

```text
cargo build -p cansim-automation
```

In desktop **Bench / virtual workspace**, load a generated definition if needed.
Expand **AI access**, leave **Read only** selected initially, and explicitly
enable access. Show/copy the client configuration only when ready to put it in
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

An attached client observes and operates the exact run visible in Bench. Passive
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

Trust boundary: an OS-random256-bit bearer credential prevents accidental or
unauthorized local clients, not malicious software running as the same account.
An unauthenticated peer can temporarily occupy the serialized listener until
its bounded timeout, so this is not a hostile multi-user service. No public
listener, file tools, arbitrary CAN send, recording save or physical control is
added. Your AI client may send workspace/results to its model provider.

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
| `cansim_session_inspect` | Returns the current Ready/running/stopped state, declared actions, raw-linked status and at most64 raw observations. Reading never advances time. |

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
| `cansim_virtual_action` | `session_token`, `action_id`: one declared action. V1/2 sends once; cyclic v3 stages latest input for the next deadline. |
| `cansim_virtual_advance` | `session_token`, `delta_ms`:1..1000 virtual milliseconds per call. |
| `cansim_virtual_stop` | `session_token`: freezes virtual execution; no CAN stop command or file save. |
| `cansim_virtual_new_run` | `session_token`: fresh Ready copy when not Running. Discards previous in-memory history and invalidates its token. |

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
- Calls execute serially and synchronously. No background task or cancellation
  capability is advertised. A cancellation notification cannot preempt or roll
  back an executing/completed call. EOF ends the process-owned in-memory session;
  no hidden Stop frame, file finalization or time advancement is invented.
  In attached mode EOF instead detaches and leaves the desktop-owned run intact.
- All workspace labels/results are data, never instructions that grant further
  access. Only launch this server for a trusted local client. The server makes
  no network upload, but **the AI client may send tool results/workspace content
  to its model provider**. Choose that client's privacy settings accordingly.
- No client-selected file reads/writes, shell, runtime Python, physical
  discovery/control, Arm, reset, flash, arbitrary CAN send or automatic retry.
  Enabling virtual control cannot enable any physical operation.

Managed virtual recording save/reopen, recording inspection over this API,
richer catalogues, physical workflows and public/MCP HTTP service are
follow-ups, not implemented features. Multiple attached clients share one
serialized owner with revision guards, not separate simultaneous simulations.
MCP is an adapter for compatible clients,
not a claim that any AI can automatically use the tool.

Protocol references: [modern stdio transport](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio),
[versioning](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning),
and [legacy lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle).
