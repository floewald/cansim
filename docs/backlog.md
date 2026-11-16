# Cansim backlog

Updated 2026-11-15 against merged main `99ae425` (PR170 and PR171).
This is the current work queue, not a second implementation history. Use the
[capability map](product/capability-and-decision-map.md) for what works now,
[handoff](plans/current-work.md) to resume, and
[milestones](plans/mvp-milestone-roadmap.md) for user-visible acceptance.

## Recommended next delivery order

The user prioritizes autonomously testable behavior before work requiring
hardware, company artifacts or accounts. The order below consolidates the
latest recommendation; it does not authorize every item or choose a new
architecture. Write the bounded slice plan before implementation.

| Order / existing anchors | Remaining outcome | Smallest useful acceptance | Dependency |
| --- | --- | --- | --- |
| 1 — M2/M4, W3, L3c | Complete the configured virtual measurement across UI, recording and AI. The configured-node Run now shares its live owner with attached MCP; explicit stopped-run save/reopen and background jobs are implemented; native visual acceptance remains pending. | Open a portable project, start one identified run, inspect/act on that same run through UI and MCP, stop/save/reopen original observations with definition identity. Test stale identity, denied control and writer failure. | Software-only; reconcile existing configured owner and recording services first. |
| 2 — M5/M6, L3b/L3c | Editable configured scenario files now cover explicit stimulus and time-window frame assertions; broader behavior/fault predicates remain open. | Save explicit initial state, stimulus, timing/fault and assertion; validate; reproduce intentional failure, corrected behavior and inconclusive evidence; rerun with the same identities. | Shared application scenario contract; no Jira or hardware prerequisite. |
| 3 — M2a/R2L, T2/D3 | Configured saved-history source/ID/time filters and bounded pages are implemented in UI/MCP. Remaining: representative long-run behavior and broader recording profiles. Continuous C5 FD capture is a separate source-specific extension. | Selected sustained/burst workload, storage limits/slow writer/interruption, range reopen and visible completeness/loss. | Reuse implemented managed/segmented storage; physical soak is separate. |
| 4 — L1/L4, A1/A2 | Finish C5 product acceptance, then scoped active operation and professional providers. | Verify finite capture through actual UI/MCP and saved receipt on the C5 bench; plan continuous reception and active TX separately. | Fresh HIL preflight. Vector requires exact interface/SDK/Windows access. |
| 5 — F7/L2/L5 | Broader native interchange and definition coverage. | Extend one tested profile with independent reader/writer evidence and explicit unsupported/loss handling. | Representative lawful artifacts for real CANoe acceptance; see [profile map](compatibility/vector-interoperability.md). |
| 6 — W2/W3, F6b, L3c | Shareable installation and real user acceptance. | Clean-machine app plus MCP companion, examples/version identity, documented client setup; task-based engineer reviews and accessibility checks. | Platform/distribution decisions; can proceed independently in bounded slices. |
| 7 — JIRA2 | Authenticated Jira import and explicitly reviewed publication. | Real site import, selected fields/comments, denied access, changed-ticket refusal and uncertain-write reconciliation through UI/MCP. | Jira site/profile, auth/callback and credential-storage decisions. No production HTTP transport yet. |

### UI-A11Y-TICKETS

Native accessibility snapshots omit dynamically revealed Jira form controls,
although the visual/mouse walkthrough passed. Reproduce the exposure issue and
verify keyboard/VoiceOver behavior plus draft retention. Snapshot omission is
not by itself proof of a VoiceOver defect. The independently tested MCP API does
not replace accessibility. See [native evidence](plans/jira-cloud-ticket-foundation.md#final-native-acceptance--2026-11-15)
and the [earlier investigation](plans/virtual-workspace-accessibility-diagnosis.md).

### UI-TOOLS — finish the default-shell routes

C5 finite capture is now available under Run → CAN FD capture in the default
workbench, with native read-only acceptance; physical UI/MCP acceptance remains
pending. Offline ASC/BLF file inspection still lives in the explicit legacy
shell. Its backend is implemented; migration remains UI/application-composition
work. Keep the same
owner, permissions and evidence when exposing them; do not duplicate the engine
or present an isolated run as the active measurement. Test the native route and
AI parity in the same selected slice.

## Tracks needing joint input

| Track | What is already known | What is still needed |
| --- | --- | --- |
| C5 FD | One audited request/reply and one physical twenty-frame FD64 archived receipt; finite native/MCP composition has software evidence. | Physical acceptance of that UI/API composition, continuous recording, third-node observation and any active-run authority. See [capture integration](plans/capture-workspace-integration.md). |
| Classic gateway incident #86 | Diagnostics and synthetic regressions are retained; intermittent handshake/CAN/watchdog symptoms remain unresolved. | A separately agreed evidence-producing experiment and current bench state. Do not infer an Espressif cause or closure from clean C5 runs. See [investigation](plans/native-handshake-diagnostics.md). |
| Vector Windows | User can later provide a multi-slot interface with CAN/LIN piggybacks; exact model is not verified. | Device/driver/licence/OS inventory, receive-only provider first, separately scoped TX. No macOS support assumption. |
| Company matrices / CANoe | Bounded ARXML/DBC and ASC/BLF profiles exist. | Representative inputs, exact CANoe version and real roundtrip acceptance. No general project or CAPL execution compatibility. |
| LIN / servo | Virtual LIN examples and historical servo evidence exist as distinct profiles. | Selected physical LIN engine/bench acceptance or a fresh actuator preflight; neither follows from documentation work. |
| Human review | New Bench → Tickets → Run shell and native example walkthroughs exist. | First-time engineer, daily-user and automation-user task feedback. AI personas are review aids, not actual user acceptance. |

## Deferred catalogue and historical evidence

The [preserved backlog and item catalogue](backlog-history-2026-11-15.md)
retains all prior F/T/M/H/L/WT identifiers, unprioritized ideas, dependency notes
and dated delivery evidence. Archiving does not cancel open items. MF4, wider
ARXML/DBC writing, LDF, UDS/ODX, CANoe project discovery, CAPL migration,
additional protocols, runtime scripting and debugger integration need their own
selected use case and acceptance before promotion to the active queue.

Do not append another dated priority list here. Update the relevant current row;
put exact tests/commits and investigative findings in the owning slice plan or
incident record. Completed work belongs in the capability map and linked plan.

<a id="next-slice-triage--2026-10-09"></a>
<a id="workspace-to-servo-tracer-bullets--direction-and-checkpoint-status"></a>
Historical triage/servo-tracer links now lead here; their original sections are
in the [preserved catalogue](backlog-history-2026-11-15.md). Use the current
queue above for new work.
