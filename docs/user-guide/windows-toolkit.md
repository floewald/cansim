# Windows Cansim review toolkit

The [current private review download](https://github.com/floewald/cansim/releases/tag/untagged-deac7b691c422e60fdb4)
provides both editions built from `d76defb`. Sign into the repository's GitHub
account to access the draft release assets.

The desktop ZIP contains `Cansim.exe`, its sibling `cansim-automation.exe`, the
CLI, Python panel examples and the experimental Vector tools. The VS Code ZIP
contains those same binaries plus `Cansim.code-workspace`, authoring tasks and
the complete source snapshot. Read the included `START-HERE.txt`; extract the
entire folder rather than moving only the executable. These are unsigned x64
review builds requiring the system WebView2 runtime. Corporate installation
policy and a permitted AI account remain the laptop owner's responsibility.
The three native executables include their Visual C++ runtime; no separate
Visual C++ redistributable is needed for them.

Launch opens the [current Bench/Run workbench](workbench-reset.md). Launching
does not open hardware. The virtual example works without Python, Rust or Node.
Use Project → Settings → AI/API access to explicitly enable the shared owner,
then choose **MCP client** or **VS Code / Copilot** as the configuration format.
For VS Code, save the copied JSON to the local workspace's `.vscode/mcp.json`.
This contains a temporary credential: never commit, share or paste it into chat.
Moving the package or re-enabling access requires refreshed client configuration.
The package does not ship credentials, automatic tool approvals or a silently
separate virtual session. See [MCP ownership and grants](virtual-ai-automation.md).

The VS Code tasks launch the included desktop, explicitly generate Python panel
JSON, validate it with the included CLI, and optionally run an isolated virtual
rehearsal. Generate needs Python 3.11 and executes the selected trusted source.
Each task asks for a JSON path: generation requires a new filename, and
validation/rehearsal use that same path. Existing generated files are preserved.
Import its output through Project → Configuration source → Import JSON. The
CLI rehearsal is separate from the desktop run; shared MCP is the way to inspect
or operate that same desktop run. `source/` contains application source for code
exploration/building and is hidden in the initial Explorer view to reduce clutter.

The [Vector integration](vector-arxml-demo.md) is included under `vector-tools/`
with its Python 3.11 offline dependencies. It remains an experimental CLI owner:
VN1640A operation is not yet connected to native Run panels/charts or physical
MCP. Loading an ARXML does not implement ECU startup, cyclic rest-bus, diagnostics,
E2E or complete CANoe-case execution. Real work-laptop definitions and hardware
acceptance are still needed. The desktop's existing physical path is the guarded
ESP profile, with its current preflight, audit and fault restrictions.

The [delivery plan](../plans/windows-toolkit.md) records exact build/verification
status. `BUILD.json` identifies the source checkpoint and hashes each packaged
file. Building and uploading are separate from signing or product release.

Client format and prerequisites follow the official
[VS Code MCP reference](https://code.visualstudio.com/docs/agents/reference/mcp-configuration)
and [Tauri Windows guidance](https://v2.tauri.app/distribute/windows-installer/).
