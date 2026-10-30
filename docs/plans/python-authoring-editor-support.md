# Editor-aware virtual workspace authoring and debugger direction

Branch `codex/python-authoring-editor-support` from synchronized main `5643b8b`.
The user wants useful software work while UI review and ESP-Prog are pending,
including editor and VS Code/debugger options. The immediate slice improves the
existing trusted Python virtual servo and cyclic examples in ordinary editors;
it does not add a debugger, extension runtime, hardware access or live Python.

## Outcome

Provide an opt-in, static-only typing route so editors can resolve the names
injected by `generate.py` and offer useful completion for existing definition
objects, without changing generated JSON or importing the Cansim helper types at runtime. Preserve
explicit trusted generation, create-new behavior, validation ownership and all
existing generated workspace semantics. Explain dynamic action-reference and
editor-path limitations; do not claim arbitrary projects gain complete type
inference. Give a deliberate VS Code/CLI workflow where useful, with no
run-on-open, run-on-save, automatic generation, debug launch or physical action.
No new AI control surface: this is an authoring aid, while existing application
validation, Python generation and MCP remain separately documented.

Document the options for standalone Espressif VS Code debugging, a future
optional Cansim editor companion, protocol-neutral debugger interfaces and a
possible integrated editor, with ownership, safety, license/distribution and
unknowns clearly separated. Update the existing backlog and current-work
pointer, not duplicate all product planning. JTAG experimentation remains
separately permissioned and must not be started as part of this slice.

## Acceptance

- Existing trusted config/panel inputs still generate byte-identical supported
  servo/cyclic JSON in isolated temporary output paths; duplicate and invalid
  behavior stays refused. Native JSON validation remains authoritative.
- The selected editor checker actually resolves supported names and rejects a
  meaningful misspelling or type error, with the exact test environment recorded;
  static hints never execute or import untrusted user code during checking.
- API impact: presentation/authoring-only, no changed engine semantics, owner,
  physical permission, generated artifact or MCP filesystem operations.
- Document supported workflow and unavoidable gaps. Independent review covers
  static/runtime drift, editor setup, safe generation, and debug claims. Apply
  the appropriate Python and docs checks; VS Code interactive acceptance and
  ESP/HIL verification remain explicitly pending when unavailable.

## Checkpoint and evidence

The bundled servo and cyclic entrypoints use `TYPE_CHECKING` imports of the
existing definition API plus an example-specific stub for the two sample action
IDs. The generator still injects the runtime objects; static checks do not
import the editor stub at runtime. The Pyright config applies to these bundled
files when their parent directory is the editor workspace. Custom dynamic
actions are validated at generation time and do not gain inferred completions.

The Python virtual-environment unit suite passed 6 tests, including pre-change
SHA-256 byte-for-byte output checks for both examples and refusal to overwrite.
Pyright 1.1.407 in a separate temporary Python virtual environment reported no
errors or warnings for the project. The static contract checks copied input,
rejects misspelled panel, source and action names, and uses a sentinel to show
that the checker did not execute the source. Actual CLI validation accepted
both explicitly generated outputs without starting a run. An attempted extra
Rust command used the nonexistent test target `workspace_json_contract`; it
failed before running tests and is not counted as evidence. `cargo xtask docs`
passed relative-link/whitespace validation for 319 Markdown files.

Independent review passed static/runtime parity, type-checker behavior,
create-new handling and roadmap claims. AI/API impact is **presentation-only**:
existing generation and application validation remain the same; MCP does not
execute Python or accept file paths. No interactive VS Code/Pylance acceptance,
general editor extension, debugger, physical behavior or industrial ECU claim.
