# Hardware device list — read-only desktop slice

## Outcome and architecture

Replace the Hardware placeholder with a bounded candidate table and manual
Refresh. React calls a narrow Tauri command; that desktop composition root
supplies the serial provider to the existing application discovery service.
The UI consumes a provider-neutral DTO. Enumeration runs off the desktop event
thread and retains typed failure categories. No new engine or registry exists.

Discovery is not connection, configuration, gateway identification or authority.
Row selection is local inspection only, not a change to an Operate session.
Opening Hardware or navigating elsewhere never enumerates automatically and
never cleans up an existing physical tool. No serial port is opened by this
slice. Only the installed serial provider is exposed; Vector is future work,
not a disabled button pretending an SDK is installed.

## Acceptance and evidence

| Claim | Evidence / nearest invalid case | Still unproven |
| --- | --- | --- |
| Provider-neutral candidate data reaches the desktop. | Rust DTO tests with a non-USB provider and USB metadata, absent/duplicate serial numbers and typed failures. | A real Vector/second-provider SDK. |
| Only manual Refresh requests enumeration. | Real component with controlled hooks and injected desktop calls; mount, selection and shell navigation make no device call. | Native window behaviour. |
| Empty and failed enumeration are different. | Empty success, failure after prior success and oversized-provider error clear prior candidates and selection. | OS completeness. |
| Newest refresh owns the visible inventory. | Deferred responses completed in reverse order; stale success/error and unmount cannot restore a previous list. | Native OS hotplug races. |
| Metadata does not imply firmware/CAN readiness. | Missing/duplicate metadata, escaped external text and explicit unverified/no-connection wording. Selection is cleared on refresh, including a removed endpoint. | ESP role, CAN reception, capabilities and TX. |

Limit is the existing application maximum of 256 candidates; no polling,
persistence, device identity matching, Connect button, bitrate editor or H2
handoff. Candidate and external text rendering uses ordinary React escaping.
Use current neutral light/dark workbench styles, not a new visual redesign.

## Workflow

Branch: `codex/hardware-device-list`, based on pushed discovery commit `3a1fb49`.
Write focused Rust mapping tests and component regressions before implementation.
Run targeted desktop Rust tests, component/shell tests and frontend build; one
read-only reviewer checks stale results and accidental hardware effects. One
final desktop Rust check/lint and documentation gate suffice: application,
adapter, domain and firmware behaviour remain unchanged, so do not rerun the
whole backend suite. Record native/HIL omissions explicitly, then commit/push.

## Progress / interruption handoff

- [x] Red-first tests (missing Rust mapping API and missing Hardware component).
- [x] Backend mapping/command and Hardware component.
- [x] Focused evidence, review and final gates.
- [x] Architecture/backlog/getting-started updated.

## Completed evidence — 2026-10-06

Focused Rust mapping tests (2), Hardware component regressions, shell
integration and the existing H2 presentation regression pass. The final
desktop Rust suite passed all 14 tests; formatting check, desktop Clippy with
warnings denied, frontend typecheck/build and documentation gate passed (106
Markdown files). One independent read-only review passed with no actionable
findings, specifically checking stale replies and accidental hardware/session
effects. The reviewer inspected tests rather than duplicating their execution.

No new dependencies, application/domain changes, firmware actions or hardware
connections were introduced. No native-window, Windows/Linux enumeration,
physical-board or Vector SDK acceptance is claimed. This slice adds a discovery
table, not a generic configuration editor or operational selection/binding.

Delivery: scoped commit/push on the branch above, reported in the final handoff;
no merge to `main`. Next smallest integration is explicit operational candidate
selection and receive-capability assessment, with separate session/safety
acceptance. A Vector SDK inventory provider requires the exact hardware/OS
selection first; no SDK support is inferred from this interface.
