# Use Cansim from a compatible AI client

The first local automation tracer exposes a **separate virtual motor workspace**
through MCP stdio. It uses the same Rust `MotorWorkspaceSession` as desktop
Bench, not a second simulator. It does **not** attach to an open desktop session,
access ESPs, control the servo, or fix the parked gateway fault.

## Start read-only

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

There is no background network listener, port, API key or cloud service to set
up. The client owns the subprocess and its standard input/output. This slice is
verified with real subprocess protocol tests, **not every AI client's settings
UI or end-to-end compatibility**. Supported MCP version:2025-11-25. A client
must negotiate initialization before calling tools.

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

Only when you want the client to operate its own virtual workspace, add:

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
Unknown fields, duplicate argument fields, wrong types, stale tokens, unsupported
actions and invalid ordering are refused. A tool execution refusal uses
`isError:true`; malformed protocol/arguments use JSON-RPC errors. After an
uncertain reply, inspect current state rather than automatically repeating a
mutation. Request IDs must be unique for the whole connection; a reused ID is
refused without executing the tool again.

Example request to a control-enabled server, after initialization:

```json
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"cansim_virtual_advance","arguments":{"session_token":"COPY_FROM_INSPECT","delta_ms":100}}}
```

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
- All workspace labels/results are data, never instructions that grant further
  access. Only launch this server for a trusted local client. The server makes
  no network upload, but **the AI client may send tool results/workspace content
  to its model provider**. Choose that client's privacy settings accordingly.
- No client-selected file reads/writes, shell, runtime Python, physical
  discovery/control, Arm, reset, flash, arbitrary CAN send or automatic retry.
  Enabling virtual control cannot enable any physical operation.

Managed virtual recording save/reopen, recording inspection over this API,
desktop-session attachment, richer catalogues and HTTP/multi-client access are
follow-ups, not implemented features. MCP is an adapter for compatible clients,
not a claim that any AI can automatically use the tool.

Protocol references: [MCP stdio transport](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports),
[lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle),
and [tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools).
