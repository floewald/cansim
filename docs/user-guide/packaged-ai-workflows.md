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
`state.running` distinguishes active from terminal history. Reports include the
latest 128 observations/decisions plus retained/omitted counts. While the run is
active, page with `{session_id, offset:0, limit:128}` for original observation
ranges. Offsets are observation indexes, not journal sequences. Stopped handles
cannot page or mutate; retain needed evidence before Stop.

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
