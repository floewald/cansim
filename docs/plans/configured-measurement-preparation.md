# Run the bench an engineer configured

Continue the local Fresh Workbench trial at 604c751. The product acceptance case
is a colleague running a configured network from Bench → Run or the terminal,
pressing Lock, finding the real reply and diagnosing a repeated or missing
request. Prepare separate offline CAN FD and LIN exercises for later isolated
HIL. No hardware use or integration of protected worktrees.

## Contract and review

- Freeze one explicit bench, start a deterministic virtual clock and support
  on-demand, periodic and receive-triggered Classic CAN frames. Existing
  servo measurements keep their own profile. Use real bus delivery counts
  and original frame/time/sequence evidence. Inputs, timing, storage and
  reaction chains must be bounded. Stop cancels pending transmissions.
- Ordinary Run uses the actual Rust owner. Preserve v1/v2 project loading,
  explicit hardware scope, stop ownership and stale-handle rejection. Check a
  second Start, a stale Stop, a cyclic response graph and a full trace.
- Optional public test-key door receiver validates frame form/ID, payload,
  HMAC and a strictly increasing counter. Receiver decisions refer to original
  input sequence. Invalid requests neither change state nor emit a reply.
  Begin each measurement from a fresh fixture state; no OEM key handling.
- UI: keep Bench for setup and Run for controls, live values and trace. The
  example and its repeatable test must work from an offline folder. Use
  external VS Code for source and an ordinary terminal or PowerShell for
  execution; no embedded IDE, arbitrary shell or external AI dependency.
- AI/API coverage: native and terminal submit the same document and operations
  to the Rust engine. Check original observations, linked decisions, a 100 ms
  virtual response deadline, invalid input and missing listener cases. Existing
  FD matrix and LIN MCP tools supply the original software rehearsal reports.
- HIL: keep the 16-byte ARXML fixture distinct from the separate C5 12-byte
  FD reference. Use the planned pair of ESP LIN Click nodes for a LIN check.
  Require a real independent capture and current board/role/pin/preflight for
  any future physical claim. No serial connection, flash or physical action.
- Risk review: inspect trace causality, freshness handling, session ownership
  and bounded execution. Product evidence includes the engineer's actual
  Bench → Run workflow and the packaged terminal path. Hardware and colleague
  usability acceptance are distinct.

## Portable folder tracer

The terminal can explicitly load a folder with digest-checked relative bench,
ARXML and inert Python source, then decode a named source-scoped signal against
original configured-run observations. Desktop preview applies the bench and an in-memory validated binding; configured
Run freezes it and projects named samples from its original trace. Reopen the
folder after restart or editing the bench.
AI/API coverage: terminal JSON covers load, execution, identity and raw-linked
signal evidence; MCP intentionally has no host-path access. No arbitrary ARXML,
Python execution, hardware behavior or physical state is established.

## Verified software checkpoint

- The virtual Door project accepts request #3, emits reply #7 and rejects
  repeated request #11 with the first accepted sequence attached. Removing
  the Door ECU produces the expected 100 ms timeout. The reference script
  compares the CLI and actual stdio MCP reports, including document digest.
- A v3 project can publish periodically, respond to a named CAN ID or send
  on demand. The measurement bounds its journal view at 1,024 original
  observations and retains the completed prefix when the limit stops a
  reaction chain. The older isolated check rejects v3 projects so it cannot
  manufacture a response attributed to an authenticated receiver.
- Opening a portable project validates relative file references and hashes,
  the generated panel binding and the selected ARXML message/signal against
  the actual source node. Python runs only when the operator explicitly runs
  its generator. The desktop can show the exact accepted Python and JSON.
- Independent review found two ambiguous C5 capture-export boundaries
  and an evidence-loss path when releasing closed native attempts. The
  separate C5 firmware checkpoint is recorded
  on `codex/c5-fd-reference` at 16f93dc. In the workbench, every eligible
  release archives the retained data first. Tests preserve failed-open
  evidence, refuse uncertain owners and exercise the ninth fake opening.
- Core gate, native tests, strict native lint, reference frontend build and
  full regressions passed. Portable-source follow-ups have focused loader,
  component and native evidence. The four software rehearsals require no
  credentials, bus access or AI provider. Physical FD/LIN exchange and
  workstation acceptance by a colleague remain pending.

## Packaged Mac receipt

The local Downloads kit contains the app and both companions built from
`fa8486c`, complete source archives for that head and C5 head `16f93dc`,
the editable Door example, a VS Code process task and self-contained guides.
All 28 file hashes matched the receipt and the macOS bundle signature verified.
The launcher's four checks passed with the packaged binaries. The command
from the VS Code task returned Door.LockState = 2 from original frame #7,
bytes 02 00. Moving a copy of the example and changing its Python panel
refused the changed source until the operator regenerated the JSON and
updated its manifest. The new panel label then appeared in the report.

The native window walkthrough was attempted. The Mac was locked and automatic
unlock failed. To complete visual acceptance, open the packaged app and use
Project → Open project folder… → Use Door example → Open project, then
Run → Start → Lock → Step → Lock. Inspect original frame #7, the replay
decision and Project → Configuration source. Software tests, the packaged
terminal and MCP runs do not establish this visual result or physical HIL.
