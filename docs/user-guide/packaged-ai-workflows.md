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
Configured network execution is currently an isolated finite run through MCP;
it does not control the live configured Run view. Shared motor recording is a
separate supported mode. Do not infer parity for unlisted workflows.

Verification includes real stdio discovery from a temporary directory outside
the repository, actual native/MCP import and regression examples, strict unknown
argument rejection, and unchanged desktop owner revision. This establishes the
bundled protocol workflow, not compatibility with every AI client or a signed
installer on every OS. Distribute the companion, editable example folders and
matching version information together; live account setup remains separate.
