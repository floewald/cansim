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

## Authorized usable-tool batch — 2026-11-15

Base `a68cd32`, first branch `codex/shared-configured-run`. User authorizes the
four recommended software outcomes through the next real blocker: shared live
configured owner; recording/reopen; authored regression scenarios; historical
queries. Integrate independently verified slices before branching the next.
No hardware operation is needed. Native visual acceptance is deferred until the
user is available; browserless/native-command/MCP evidence is explicit.

First slice: move configured lifecycle into an application owner, consumed by
native and optional attached MCP through the exact same adapter instance.
Preserve portable-project bindings, existing simulation semantics and bounds.
Every mutation checks instance/run/revision; failed admitted operations consume
a revision because bounded execution can retain a partial prefix. Reads never
advance time. Explicit read-only/control grants and revocation apply to the
configured owner too. No new recording format, source or physical authority.

Acceptance and boundary evidence:

- Application lifecycle: one active run, stable original frames, monotonic
  revision; stale/foreign selections and duplicate Start refuse without effects.
- Native/MCP composition: native Start → MCP Send/Advance → native same report;
  reverse direction, read-only refusal, revoke, replaced identity and concurrent
  same-revision mutation. Real loopback and stdio forwarding, no fallback owner.
- UI command client forwards current scope, refreshes externally changed state
  and retains uncertainty after a lost mutation; automated component evidence.
- Bounded existing 1,024-frame profile, no wall-time execution or filesystem
  work while holding the owner lock. Export/recording is the next slice.
- One adversarial review of CAS/revocation/identity before core, native and
  affected frontend final gates. No native visual or HIL claim.

AI/API impact: covered by attached configured inspect/start/operate/stop tools,
strict schemas and embedded workflow guidance. Standalone finite execution stays
explicitly separate; no tool implicitly enables a bridge or another owner.

Shared-owner checkpoint: application red-first scope/failed-operation regression
passes. Actual stdio → authenticated bridge → shared adapter tests prove both
mutation directions, exact raw/scope equality, read-only refusal, competing CAS,
EOF and Disable preserving the run. Native portable bindings remain frozen.
Frontend regressions prove scope forwarding, terminal evidence after external
Stop, explicit uncertainty recovery and rejection of late passive replies.
One targeted Terra read-only review passed ownership/CAS/revocation; subsequent
terminal-snapshot follow-up retains no active authority and has focused tests.
Final gates PASS against code `3ef09e6`, base `a68cd32`: full core check, all
156 native tests and strict native lint, reference Node 24.21/npm 11.19 clean
install/build/full frontend suite. Logs: `target/cansim/shared-configured/`.
The final core gate includes the additional queued-revocation/tail-bounds tests.
No native visual/HIL claim. Recording/scenarios/queries remain the next slices.

## Configured recording slice — 2026-11-15

Base `543e113` after PR173; branch `codex/configured-run-recordings`. Add an
explicit background Save for the stopped bounded configured run, catalogue
discovery after restart, and immutable reopen through shared native/MCP services.
Reuse the configured original observation/report projection and exact frozen
bench document; keep this private configured snapshot distinct from motor and
physical formats. No additional simulation, live durability, continuous intake,
replay or universal power-loss guarantee. Maximum source remains 1,024 frames.

Acceptance: original frames/decisions/time/definition identity survive real-file
save/reopen; active/wrong/stale saves refuse; create-new storage never overwrites;
truncated/corrupt/pending artifacts never claim completion; write failure leaves
source evidence available. File work runs on a bounded background job, with
passive progress/results and no storage under the run mutex. One job in flight;
16 terminal job receipts retained; no lifetime connection limit. Host Settings
binds the directory, clients receive IDs, never arbitrary paths. Catalogue
candidates are not verified until Open. Native Save and saved-recording view
use these services; final visual acceptance remains pending availability.

AI/API: attached tools for save, list/open jobs and job inspection. Saving needs
virtual-control access and exact terminal scope; immutable list/open requires
read access. Disable fences new admission; admitted jobs can finish. Lost replies
require job inspection rather than replay. Deterministic real-file, blocked-writer
and actual bridge composition regressions precede one bounded review/final gate.

Review findings closed with red-first regressions: failed Open clears the prior
selection, and completed Open jobs expose bounded original observation/decision/
signal pages (including rows omitted from MCP's summary). Frame-bound stopped
engines retain an active owner handle until explicit Stop. Background receipt
eviction is tested beyond 16 admissions; blocked storage leaves status accessible.
Storage failure, stale scope, restart, pending/truncated files, read-only denial
and real bridge save/reopen are covered. Final gates PASS on code `417d1eb`, base `543e113`: 1,055 core tests via
`cargo xtask check`, 156 native tests and strict lint, reference-runtime clean
frontend install/build/full suite. Final toolbar guard received build/reset-suite
recheck. Logs in `target/cansim/configured-archives/`. Native visual acceptance
and continuous recording remain unproven.

## Authored scenario slice — 2026-11-15

Base `018abb3` after PR174. Outcome: editable/saveable local JSON scenarios with
frozen configured bench, named scenario/ticket reference, explicit Send/Advance
steps and frame-count assertions over inclusive virtual-ms windows. Initial
state is the selected engine's deterministic fresh startup at time zero; arbitrary
ECU initialization/scripts and wire faults remain unsupported. Missing sends,
changed configured payloads and delayed stimulus are explicit controller/config
changes, not rewrites of observations. Run is isolated from the live workspace.

Acceptance: strict whole-document validation before execution; same document
produces equal original trace/verdict; intentional failed counts, corrected
stimulus, exact-window boundary and aborted/frame-bound execution respectively
produce fail/pass/pass/inconclusive. Invalid node/range/duplicate/oversized input
refuses before any run. At most 256 operations, 32 assertions and 1,024 observed
frames; incomplete execution preserves its prefix but makes no passing assertion.
Report includes original sequences/timestamps, scenario/definition/build input
identities and completed operation count. No arbitrary ticket prose execution.

Native Tickets editor loads/saves create-new JSON files and runs only explicitly;
CLI and MCP use the same application operation. Native visual acceptance can
remain pending. AI/API impact covered by strict validate/run tools, bundled
workflow/example, no file paths in MCP, read-only cannot run. One targeted review
of assertion windows, completeness and isolation; final core/native/frontend
gates. Historical filters remain a subsequent slice.

Scenario checkpoint: red-first application/API tests cover missing/corrected
stimulus, inclusive boundary/late send, wrong bytes, future-window refusal and
frame-bound inconclusive prefixes. Strict document parsing rejects duplicate and
unknown keys. Native file helper roundtrip refuses overwrite; editor freezes
in-flight input, clears stale results, preserves cancelled edits and rejects a
foreign input digest. Actual attached bridge proves read-only refusal, original
report parity and owner isolation. Review's escaped-input reply-size finding is
closed by a maximum-size real-bridge regression; reports retain input hashes
instead of echoing escaped source. Validate/export retains exact source for
caller-owned saving. Final gate evidence on code `7297a29`, base `018abb3`:
`cargo xtask check` passed formatting/lint/application tests, then exposed stale
AI catalogue count fixtures. Corrected fixtures passed the focused contract and
remaining workspace all-target/doc tests, automation strict lint, formatting and
docs checks (`core.log` + `core-resumed.log`). All 157 native tests/strict lint
and reference clean frontend install/build/full suite passed. Logs are under
`target/cansim/authored-scenarios/`. Native visual acceptance remains deferred.

## Historical query slice — 2026-11-15

Base `82c0a99` after PR175; branch `codex/configured-history-queries`.
Outcome: filter immutable reopened configured observations by exact source,
standard Classic CAN ID and inclusive virtual nanosecond bounds; page the matching
rows through native UI and attached MCP. No new recorder, indexing, replay,
decoding or physical access. The source is the existing maximum 1,024-frame
configured archive; this is not a large-recording performance claim.

Acceptance: application query preserves original order/sequence/bytes; offset
counts matches, page limit 1..128; empty result is explicit, invalid bounds or
out-of-range offset refuse. Decimal-string times at the boundary preserve u64
precision. Query refers to an exact completed Open job and recording identity;
foreign/expired/running jobs refuse. Reading never mutates the live engine or
rereads storage. UI filters invalidate old results and late replies cannot replace
another recording/filter selection. No matches means no match in retained data,
not proof of physical silence or recording completeness.

AI/API coverage: same application filter and archive adapter under both native
command and read-only attached tool. Result includes query, job/recording identity,
original rows, retained/matched counts and next offset. No retry or source access.
Actual bridge roundtrip over a real saved/reopened file checks parity, strict
input, revoked access and unchanged owner. Lowest-layer boundary/paging/precision
regressions and frontend stale-selection tests precede one targeted review of
identity, paging and absence semantics. Final core/native/frontend gate; native
visual walkthrough remains pending. This completes the agreed four-slice batch.

Query checkpoint: red-first application tests verify exact boundaries, filter-
before-page ordering, empty/invalid cases and u64 precision. Real archive tests
verify receipt eviction and queries after file removal; attached read-only MCP
matches the native adapter and leaves an active run unchanged. Frontend model
and actual component tests cover filter binding, match paging, exact strings,
late/foreign replies and scoped empty results. One targeted Terra review found
a missing working AI example; closed by the guide plus executable workflow
example. Final gates PASS on code `994b369`, base `82c0a99`: 1,064 core tests
via `cargo xtask check`, 157 native tests and strict lint, reference Node 24.21/
npm 11.19 clean frontend install/build/full suite. Logs:
`target/cansim/configured-history/`. Native visual acceptance remains deferred.


## Native batch acceptance — 2026-11-15

Verified the unchanged product tree at main `195e891` (PR176) using an isolated
`Cansim Batch Acceptance` native wrapper and Vite port 1436, with fresh application
settings. Native build passed; log:
`target/cansim/configured-history/native-walkthrough-build.log`. Receipt branch
`codex/configured-native-acceptance` changes documentation only.

Tickets → Scenarios: the owned missing-door example produced FAIL with zero
observations. Editing cleared the old verdict. Adding an explicit `door_ecu`
send before the 100 ms advance produced PASS with one original observation and
two completed operations. Native Save created a new local JSON file; replacing
the editor with the example and explicitly reopening that file restored the
correction without running it. Explicit Run produced the same passing counts.

Configured Body CAN bench: Start, one Lock command, 100 ms Advance, Stop, then
Save completed. Catalogue refresh and Open of recording prefix `40dc3f86f7f5`
retained two original observations: sequence 3/source `lock_switch`/ID 0x301/
`01 00 01 FF E0 BC 92 3D`, and sequence 7/source `door_ecu`/ID 0x302/`02 00`, both
at virtual time 0. The saved definition remained inspectable. Filtering 0x302
returned only original sequence 7. Editing the filter cleared prior rows;
filtering 0x7ff returned an explicit zero-match result with the retained-data
limitation. Previous/Next were disabled for these small results.

End state: configured run stopped, saved archive open. No physical connection,
serial command, flash or external account access occurred. This closes the
previously deferred native walkthrough for the four-slice batch. It does not
add manual large-page/restart coverage (automated tests cover those), long-run
performance evidence, accessibility certification or physical acceptance.

## Configured CAN FD nodes — 2026-11-16

Base `aab1027` (compact controls PR182); branch `codex/configured-fd-nodes`.
Software-only next slice in the authorized batch. Add explicit v4 Classic/FD
network configuration and standard-ID FD data publishers to the existing
configured virtual owner. Keep v1–3 input and recordings compatible.

Acceptance: mixed Classic/FD64 configured nodes publish on demand and periodically
through the canonical virtual bus; original sequences, timestamps, exact payload,
DLC, BRS and ESI survive UI/MCP projection, Stop/Save/reopen and historical query.
Exact legal FD lengths only, no padding or truncation. FD on a Classic network,
legacy documents with FD fields, unsupported ID/form and incompatible physical
bindings fail before execution. Classic receive triggers cannot react to FD
with the same numeric ID; explicit FD receive triggers are separate. The public
authenticated fixture remains Classic-only. Existing frame/time/operation bounds,
shared revision guards and read-only/revoked access remain unchanged.

Bench supplies network/frame controls; Run keeps the existing virtual lifecycle.
Legacy and FD archives remain versioned and strictly checked, and portable
decoding reconstructs the actual frame form rather than reinterpreting bytes.
Authored scenarios explicitly refuse v4 benches, including v4 Classic; a later
slice must version scenario results and assertions before accepting them. Core/schema, real-file and actual attached-MCP regressions plus
frontend component coverage precede one focused frame-fidelity/compatibility
review, core/native/frontend gates and a native virtual walkthrough.

Non-goals: extended identifiers in this configured profile, remote frames, wire
arbitration, physical simulation/TX, another gateway, HIL, LIN or hardware design.
CAN FD hardware is not required for this virtual slice. It does not resolve the
Classic handshake incident or establish continuous physical capture reliability.
AI/API impact: existing shared operations accept the versioned definition and
return faithful FD rows; embedded guide and examples explain the new schema.


Acceptance checkpoint: the actual attached MCP regression first exposed the
legacy motor preparation path rejecting v4; preparation now explicitly returns
`configured_virtual_nodes` with no motor virtual document. Red then green is
preserved in `target/cansim/configured-fd-red.log` and `configured-fd-mcp.log`.
The later large-run bridge regression passes 1,000 FD64 frames through bounded
128-row replies, preserves every byte/flag/time/sequence and refuses limit 129.
Real-file save/reopen, rehashed malformed archives, Classic near misses and
portable ARXML FD16 decoding are covered. One bounded Terra review found no
P1/P2 issue in schema, fidelity, persistence or execution boundaries.

Native acceptance used the isolated Batch Acceptance wrapper on port 1436:
author a node in Bench, switch network to FD, edit its form and paste all 64
bytes 00..3f with BRS on/ESI off, Start, Send, Step 100 ms, Stop, Save, Refresh,
Open and filter 0x500. Both live and reopened rows show original sequence 3,
time zero, DLC 15 and all 64 bytes. Saved recording prefix `e6714080a5ed`.
Physical selection/gateway binding remains unsupported. No hardware was opened.
The first automated typing action entered a truncated string; validation refused
it and pasting the complete string succeeded. This was an input automation issue,
not silently truncated stored data. The archive table wraps large payloads; a
compact expandable row is a future presentation improvement, not data loss.


Final gates pass: `cargo xtask check` (including actual packaged FD workflow),
158 native tests and strict native lint, reference Node 24.21.0/npm 11.19 clean
install/build/full frontend suite. The late embedded example also passed its
four focused workflow tests and refreshed automation lint/format/docs checks.
Logs are under `target/cansim/configured-fd/`. Native/virtual evidence above does
not establish physical node execution, continuous capture or general ARXML FD
coverage (the current ARXML FD profile remains 16 bytes).
