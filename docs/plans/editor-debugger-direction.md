# Editor and debugger direction

This is a staged proposal for discussion, not an implemented debugger, a
commitment to embed VS Code, or permission to operate the bench. The immediate
product remains the servo demonstration and useful CAN workbench. The user is
reviewing the UI; debugger/editor investigations can progress independently
where they do not preempt that evidence.

## What each piece does

- **Cansim** owns the project definitions, virtual/physical session, trace,
  simulation, validation and authority. Editors and AI clients should use the
  same application contracts instead of implementing a second simulator.
- **An editor** helps write and validate definitions or code. A small optional
  VS Code companion could add completion, navigation and diagnostics while
  keeping Cansim-owned files and Vector imports separate. First improve the
  existing Python authoring experience; no automatic execution of Python on
  opening or saving a file.
- **A debugger** can show target program state and, with different authority,
  halt, step or change it. Symbols from a matching firmware build describe
  names and locations, not live values or proof that the program executed.
  A CAN signal watch and an ECU internal-variable debugger are different
  sources of evidence.
- **DAP** is a protocol between a debugger UI and a debug adapter, not a
  debugger or ECU transport. VS Code can use external adapters; Cansim could
  later consume a suitable backend without making VS Code its engine.
  See the [VS Code debugger extension guide](https://code.visualstudio.com/api/extension-guides/debugger-extension)
  and [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/).

## Options

1. **Use existing VS Code + Espressif tools.** Espressif documents a VS Code
   extension driving a debug adapter, target-specific GDB and OpenOCD; the
   selected probe bridges to the chip's JTAG interface. This is the first
   candidate for a separately authorized ESP investigation and does not depend
   on Cansim implementing debugging. Configuration depends on actual probe,
   target, wiring, software and matching ELF; do not copy a generic launch
   recipe blindly. [Espressif debugging guide](https://docs.espressif.com/projects/vscode-esp-idf-extension/en/latest/debugproject.html),
   [ESP-Prog-2 guide](https://docs.espressif.com/projects/esp-dev-kits/en/latest/other/esp-prog-2/user_guide.html).
2. **Optional Cansim companion extension.** Start from a concrete developer
   task such as validating an authored virtual definition or navigating from
   a trace to an exact source. Use existing structured services and preserve
   selected owner, credentials, revocation and evidence identity. An extension
   would be a separate client, not a prerequisite for the desktop demo; its
   packaging and suitable local transport need a dedicated slice.
3. **Cansim debugger integration.** Begin with a fake, read-only backend and a
   matching-symbol identity, unavailable/optimized-out values and explicit
   observation clocks. Prove its UI/API against representative cases before
   selecting a real backend or adding run control. Bus and debugger clocks do
   not become correlated simply by appearing side by side. Writes, breakpoint,
   halt, step and reset have separate semantics and authority. See backlog
   D8/L10.
4. **Integrated editor or Code OSS fork.** Investigate only when a concrete
   workflow shows why a companion is insufficient. An embeddable editor
   component and the full VS Code workbench are different choices, with
   different maintenance, distribution and integration costs. Microsoft's
   [FAQ](https://code.visualstudio.com/docs/supporting/faq) distinguishes the
   MIT-licensed Code OSS source from the separately licensed Microsoft VS Code
   distribution and proprietary services. Verify individual component,
   extension, trademark and marketplace terms before distributing anything;
   neither a fork nor a marketplace entitlement is selected here.

## ESP-Prog and the paused watchdog investigation

The repository inventory describes the planned probe as ESP-Prog-2, which is
not automatically interchangeable with the original FTDI-based ESP-Prog.
Confirm the model of the delivered unit, its connection and
appropriate OpenOCD configuration. The separately parked gateway worktree and
its uncommitted/ignored evidence must be preserved. Before any debugger
connection or other HIL activity, obtain fresh user authorization and follow
the [bench entry](../../hil/README.md) and [actuator/debugger preflight](../../hil/docs/servo-actuator-preflight.md#debugging-with-an-actuator-attached).
Begin with actuator power disconnected; a halted CPU or host Disarm does not
prove PWM outputs stopped. Even a nominal attach/launch can halt or reset the
target, and reads/evaluation can have side effects depending on the target.

Espressif documents that OpenOCD disables interrupt and task watchdog hardware
timers at breakpoints and does not re-enable them on resume. Thus a debug run
can change the watchdog phenomenon we want to investigate; retain debugger
conditions and separate an unmodified normal-timing reproduction. Source:
[ESP-IDF watchdog notes for JTAG](https://docs.espressif.com/projects/esp-idf/en/latest/esp32/api-reference/system/wdts.html).
The exact paused incident remains unresolved; this is a research finding, not
an explanation of its cause or evidence that a particular configuration works.

## Suggested sequence and open decisions

1. Try the static editor-help tracer and obtain the user's Mac/UI feedback;
   keep the virtual servo workflow the demonstration benchmark.
2. Try the bounded [VS Code companion tracer](vscode-workspace-validation.md):
   it validates a saved virtual motor workspace with the existing CLI. It does
   not attach to the desktop owner. For later live trace/source navigation,
   determine secure owner attachment; the current MCP bridge is not a public
   HTTP API. Do not infer field-level editor diagnostics from CLI text.
3. Once the probe arrives, separately authorize a scoped standalone debug
   experiment and its power/ownership preflight, matching the actual firmware and
   toolchain. Compare debug-modified conditions with an independently observed
   non-debug run as appropriate; do not bypass the paused fault's safety rules.
4. If ECU internal variables are actually useful in the engineering workflow,
   prototype a fake read-only debugger data source with explicit source/build
   and clock identity, then evaluate a specific real target. Add control only
   under a separate safety/authority decision.
5. Decide whether Cansim needs an integrated code editor after real authoring
   and colleague feedback. General panel editing, arbitrary ECU behavior,
   import compatibility and configurable CAN FD/LIN remain separate backlog work.

No step above authorizes serial access, flashing, resetting, debugger attachment,
actuator movement or operation of a physical CAN/LIN bus.
