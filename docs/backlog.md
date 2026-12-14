# Cansim backlog

Updated 2026-11-16; compact controls merged as PR182.
This is the current work queue, not a second implementation history. Use the
[capability map](product/capability-and-decision-map.md) for what works now,
[handoff](plans/current-work.md) to resume, and
[milestones](plans/mvp-milestone-roadmap.md) for user-visible acceptance.

## Recommended next delivery order

Latest user priority: make the physical CAN FD workflow useful on the existing
gateway/ECU bench. Incremental C5 recording and saved-history browsing are implemented in the current
software slice, limited to 30 seconds by production firmware. Negotiated longer
C5 capture duration is next, followed by scoped
physical transmission. Further virtual-only product features are deferred;
software fixtures remain essential regression evidence for the physical path.
The catalogue below preserves the earlier preparation order, not current priority
or permission for hardware actions. See the [handoff](plans/current-work.md).

| Order / existing anchors | Remaining outcome | Smallest useful acceptance | Dependency |
| --- | --- | --- | --- |
| 1 — M2/M4, W3, L3c | Complete the configured virtual measurement across UI, recording and AI. The configured-node Run now shares its live owner with attached MCP; explicit stopped-run save/reopen and background jobs are implemented; native visual acceptance passed on 2026-11-15. | Open a portable project, start one identified run, inspect/act on that same run through UI and MCP, stop/save/reopen original observations with definition identity. Test stale identity, denied control and writer failure. | Software-only; reconcile existing configured owner and recording services first. |
| 2 — M5/M6, L3b/L3c | Editable configured scenario files now cover explicit stimulus and time-window frame assertions; broader behavior/fault predicates remain open. | Save explicit initial state, stimulus, timing/fault and assertion; validate; reproduce intentional failure, corrected behavior and inconclusive evidence; rerun with the same identities. | Shared application scenario contract; no Jira or hardware prerequisite. |
| 3 — M2a/R2L, T2/D3 | Configured saved-history source/ID/time filters and bounded pages are implemented in UI/MCP. Bounded Classic8/FD64 snapshot measurements now cover 0/256/1024 frames, exact restart/reopen and explicit limit refusal. The accepted-prefix journal release prerequisite now has core and real-file tests; configured continuous recording remains pending. Remaining: continuous configured production/storage policy, representative long-run behavior and broader recording profiles. Continuous C5 FD capture is a separate source-specific extension. | Selected sustained/burst workload, storage limits/slow writer/interruption, range reopen and visible completeness/loss. | Reuse implemented managed/segmented storage; physical soak is separate. |
| 4 — L1/L4, A1/A2 | One finite C5 shared UI/MCP capture passed; configured virtual multi-node FD is implemented in the current slice; next are continuous reception, scoped active operation and professional providers. | Preserve mixed Classic/FD identity through virtual UI/MCP and archives; validate continuous physical capture and active TX in separate bounded slices. | Virtual nodes need no hardware. Physical extensions need fresh HIL preflight. Vector requires exact interface/SDK/Windows access. |
| 5 — F7/L2/L5 | Broader native interchange and definition coverage. | Extend one tested profile with independent reader/writer evidence and explicit unsupported/loss handling. | Representative lawful artifacts for real CANoe acceptance; see [profile map](compatibility/vector-interoperability.md). |
| 6 — W2/W3, F6b, L3c | Shareable installation and real user acceptance. | Clean-machine app plus MCP companion, virtual multi-node example, and preassembled enclosed hardware with fixed connectors; compact controls/contextual help, task-based engineer reviews and accessibility checks. | Platform/distribution decisions; can proceed independently in bounded slices. |
| 7 — JIRA2 | Authenticated Jira import and explicitly reviewed publication. | Real site import, selected fields/comments, denied access, changed-ticket refusal and uncertain-write reconciliation through UI/MCP. | Jira site/profile, auth/callback and credential-storage decisions. No production HTTP transport yet. |

### UI-A11Y-TICKETS

Native accessibility snapshots omit dynamically revealed Jira form controls,
although the visual/mouse walkthrough passed. Reproduce the exposure issue and
verify keyboard/VoiceOver behavior plus draft retention. Snapshot omission is
not by itself proof of a VoiceOver defect. The independently tested MCP API does
not replace accessibility. See [native evidence](plans/jira-cloud-ticket-foundation.md#final-native-acceptance--2026-11-15)
and the [earlier investigation](plans/virtual-workspace-accessibility-diagnosis.md).

### UI-TOOLS — finish the default-shell routes

C5 finite capture is now available under Run → Finite capture in the default
workbench, with native read-only acceptance and one physical shared-owner
twenty-frame capture/Stop/archive/reopen receipt. Offline ASC/BLF file inspection still lives in the explicit legacy
shell. Its backend is implemented; migration remains UI/application-composition
work. Keep the same
owner, permissions and evidence when exposing them; do not duplicate the engine
or present an isolated run as the active measurement. Test the native route and
AI parity in the same selected slice.

### HW-KIT1 — modular enclosed interface for colleague pilots

Deferred to a separate hardware-design session at the user's request. Design an
inexpensive Cansim-owned interface with a base/carrier and replaceable bus
modules, inspired by the modular role of a CANcase, without assuming Vector
piggyback pinout, SDK or mechanical compatibility. First prototype should assess
reuse of the existing ESP32-C5 board and assembled CAN FD Click; future LIN
modules are a design provision, not current implementation or HIL scope.

Colleagues should receive an assembled enclosure with labelled USB/bus
connectors, mechanically retained boards and fixed internal connections, with
no breadboard wiring or routine internal jumper adjustment. Define termination
handling explicitly (for example an accessible labelled switch or supplied
terminators); do not hard-wire every future bus node as an endpoint. Module
replacement is power-off unless a later design explicitly proves hot-plug use.

In the separate session, verify exact board/Click revisions and schematics,
controller versus transceiver roles, available channels/pins, module connector
keying, power/standby defaults, protection/isolation needs and recovery/programming
access. Agree pilot quantity, unit-cost target, connector preference and whether
the kit is limited to an isolated training bench before selecting parts. A Click
alone is not a complete USB gateway; current firmware/provider compatibility
must be checked for the assembled design.

Deliver editable KiCad schematic/PCB, BOM with sourced cost estimates and
assembly options, FreeCAD enclosure with STEP/STL exports, assembly/pinout notes,
and a staged electrical/firmware/host acceptance plan. FreeCAD is available;
KiCad may be installed by the user. Start with a requirements/block diagram and
carrier-versus-custom-board comparison, then a reviewable first-channel design.
ERC/DRC and mechanical checks precede fabrication; measured prototype acceptance
precedes colleague delivery. Manufacturing orders, purchases, installations and
physical tests require their own authorization. No full vehicle qualification,
production readiness or solution to Classic incident #86 is implied.

AI/API impact: preserve the shared provider model and explicit hardware authority;
expose actual module/channel capabilities and device identity to both UI and API.
Module discovery, extra channels and LIN transport may require separate firmware
and host work; modular hardware does not implement these capabilities by itself.

## Tracks needing joint input

| Track | What is already known | What is still needed |
| --- | --- | --- |
| C5 FD | One audited request/reply, finite commissioning receipt and one physical shared native/MCP twenty-frame capture with exact archived payloads. | Incremental recording software is prepared with HIL pending; negotiated capture beyond the firmware’s 30-second limit, third-node observation and active-run authority remain open. See [capture integration](plans/capture-workspace-integration.md). |
| [Missing chart history](plans/physical-chart-disappearing-samples-report.md) | On 2026-11-04 the operator reported disappearing points. A screenshot also shows a source-health warning. | Identify the build and compare the same interval in the chart and original recording offline. Cause and recording completeness remain unknown. |
| Classic gateway incident #86 | Diagnostics and synthetic regressions are retained; intermittent handshake/CAN/watchdog symptoms remain unresolved. | A separately agreed evidence-producing experiment and current bench state. Do not infer an Espressif cause or closure from clean C5 runs. See [investigation](plans/native-handshake-diagnostics.md). |
| Vector Windows | User can later provide a multi-slot interface with CAN/LIN piggybacks; exact model is not verified. | Device/driver/licence/OS inventory, receive-only provider first, separately scoped TX. No macOS support assumption. |
| Company matrices / CANoe | Bounded ARXML/DBC and ASC/BLF profiles exist. [ARXML matrix inspection](plans/wide-fd-matrix.md) supports explicitly tagged FD data up to 64 bytes. | Representative inputs, exact CANoe version and real roundtrip acceptance. No general project or CAPL execution compatibility. |
| LIN / servo | Virtual LIN examples and historical servo evidence exist as distinct profiles. | LIN is out of scope until the user resolders the Click. Later selected physical LIN acceptance or fresh actuator preflight is separate. |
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
