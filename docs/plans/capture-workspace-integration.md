# C5 workspace native and MCP integration

Base3859eba (PR167), deep lane. Complete C5-CAPTURE-INTEGRATION offline: native
workspace settings/load/save, explicit operator enable, finite capture status,
Stop/resource close, original evidence pages and archive jobs. An explicitly
shared MCP connection uses the exact same application owner and structured DTOs.
No new protocol, TX, firmware change, HIL run, continuous capture or chart claim.

## Boundaries and authority

Native creates one CaptureWorkspaceHost using the existing GatewayLeases registry.
Its operator-only IPC installs a validated definition, enables reviewed scope,
disables or reviews a retained fault. JSON files contain policy only. Loading,
editing, passive refresh and AI connection never open a port. Native settings
show full target/both rates and policy; deliberate enable confirms current bench
readiness. A finite Start remains separate, with explicit Stop before its hard
maximum lifetime. Source/Stop/archive states remain distinct.

The existing authenticated desktop bridge gains an optional capture capability,
never a host approval capability. A revocable client lease is checked while
holding the same application mutex as admission; bridge revocation takes that
mutex before disabling the lease. Closing the AI bridge does not revoke the
workspace's grant or cancel a capture already dispatched by the native owner.
The actual host still revokes at app exit. Legacy virtual-only bridges stay so.

Expose passive capture status and pages only when that capability is attached.
Start/Stop/export/release additionally require both explicit host bridge scope
and `--allow-physical-capture` client launch opt-in. Neither virtual-control flag
nor client metadata widens it. Every operation binds process/owner scope and
attempt; Start additionally binds exact target, grant epoch and next ordinal.
No AI enable, workspace replacement, reset or fault-clear tool. An existing
read-only document tool can prepare/propose changed configuration.

Export uses one host-configured application recording directory and generated
owner/attempt names; no arbitrary client path or file overwrite. Source origin
is supplied by host composition (live in production, synthetic in tests).
Archive jobs stay separate from source and remain observable after failure.
Pages are capped to32 original records for the bounded bridge reply. Full typed
admitted CAN/FD identity is projected separately from raw read/write bytes and
unadmitted/diagnostic records. Client disconnect does not invent Stop or Save.

## Acceptance and evidence

| Boundary | Evidence and near miss | Still unproven |
| --- | --- | --- |
| Host/client lease → admission | Red-first revoked/foreign/stale/duplicate tests; explicit control flag intersection | Hostile in-process code isolation |
| Real loopback MCP → exact owner | Actual SDK fixture Start/Stop/page/export, native snapshot parity; no self-enable, readonly/virtual flag refusal | Physical device behavior |
| Native settings/save → owner | Same canonical definition; cancel/no-overwrite, stale review/refused target; actual native command tests | Arbitrary network formats |
| UI → common native DTO | No mount-open, duplicate pending/stale-result guards, fault/revoked controls and explicit release | HIL reliability |

One named adversarial plan review: a client launch flag or queued request gaining
physical access across bridge/workspace revocation. Focused red/green tests,
strict native lint, reference frontend build/aggregate and one full core gate;
isolated native walkthrough with synthetic/inert data only. HIL remains pending
fresh operator confirmation and a separately authorized physical procedure.

Review finding closure requires deterministic real-bridge tests: pause Start
immediately before capture-owner admission, revoke the bridge or disable/replace
the workspace, then release it and assert no provider dispatch. Inverse ordering
keeps admitted work attributable and does not claim Stop. Explicit physical
client flag alone and virtual permission alone also refuse without host scope.

## Implementation checkpoint

The named review's queued-admission finding is closed by actual bridge tests
that pause immediately before the capture owner, then revoke the connection,
disable or replace the workspace: all dispatch zero openers. The inverse order
retains admitted work without inventing Stop. Additional host/client flag
intersection and non-delegable connection tests cover scope widening.
Actual SDK-produced bytes pass the bridge and the same native API projection,
with full FD payloads, explicit Stop, archive reopen and synthetic provenance.
Concerned decoded frames retain raw evidence but are never labelled admitted.

Native 139 tests and strict all-target lint pass. Native-produced settings DTO
feeds the frontend component fixture; browserless tests cover passive mounting,
duplicate Start, stale refresh, uncertainty and explicit receipt release.
Final core gate passes (format, strict lint, tests and 379 Markdown files);
reference Node 24.21 frontend build and complete aggregate pass after the polling
repair. The inert native walkthrough remains pending while the Mac is locked.
AI/API impact: covered for finite capture/evidence/export. Host approval remains
operator-only; AI can inspect/propose settings, not approve itself. No physical
run, reset, firmware change or continuous-recording acceptance is claimed.

A red-first frontend regression also found passive polling acknowledging a lost
reply. Refresh now acknowledges uncertainty only when explicitly requested by
the operator; passive polling keeps controls blocked. Focused red/green passes.
Native visual walkthrough is currently blocked by the Mac lock; the isolated
`/tmp/Cansim Capture Test.app` wrapper is prepared, with inert read-only input
at `/tmp/cansim-capture-workspace-input.json`. No physical Start is planned.

## Resume at the native check

All software gates are complete. The owned temporary app/dev server was stopped;
no device was opened. Restart Vite on port 1433 and open the isolated
`/tmp/Cansim Capture Test.app` after unlock. In Bench, expand Physical C5 capture
workspace, load the inert `/tmp/cansim-capture-workspace-input.json`, Apply, verify
read-only/disabled and disabled Start, then exercise Save cancel and create-new
JSON under `/tmp`. Do not enable physical access or Start. Check layout and retain
that native result before completing the PR/merge. The wrapper contains the
verified native binary; frontend Vite serves the final polling fix.

Logs are local under `target/cansim/capture-workspace-integration/`: core gate,
139 native tests, native strict lint, reference frontend build/aggregate and the
red/green polling regression. No HIL, long-running capture, native rendering or
complete-backlog claim follows from the automated checks. Next after integration:
bounded scenario/report comparison, then Jira controlled HTTP fixtures.

## Native acceptance — 2026-11-14

The Mac was unlocked and the isolated native walkthrough passed at code0148efe.
Loaded the owned read-only example, applied it, observed disabled access with
Enable/Start/Stop disabled, cancelled Save and observed its explicit cancellation
receipt, then saved a new JSON file. The saved
`/private/tmp/cansim-capture-native-verified-20261114.json` equals the original
input structurally, including read-only policy and placeholder endpoint. Native
controls/status rendered legibly. No hardware grant, Start, AI access enable or
serial action occurred. This closes the earlier Mac-lock blocker; live data
layout, other platforms and physical integration remain unproven. All required
software and native acceptance is complete; integrate this bounded slice next.


## Default workbench route — 2026-11-16

Base `779a272`; branch `codex/c5-workbench-route`. Outcome: expose the existing
finite C5 workspace under Run → CAN FD capture in the default workbench, with
its own target/status/evidence and persistent navigation state. Reuse the same
native commands and shared MCP owner; no firmware, protocol, new grant, physical
TX, continuous intake or change to configured/motor recording semantics.

Acceptance: selecting the mode and visiting Bench/Tickets performs passive reads
only; returning preserves draft, pending/uncertain controls and evidence. A
capture started through the shared API becomes visible through passive polling.
The selected C5 view must never display the servo project's controls, charts or
hardware-disconnected claim as its own state. A visible capture status/return
route remains outside that view while a source is open or needs attention.
Explicit operator approval, Start/Stop, source closure, archive and fault outcomes
retain existing semantics. The view follows the current light/dark theme.

Use actual React component regressions with native-produced snapshot fixtures,
including an externally started attempt and a lost reply across navigation;
reuse existing capture authority/API tests unchanged. AI/API impact: covered by
the existing shared operations; this route does not add an alternative owner.
One targeted review covers hidden ongoing source/uncertainty or misattributed
project status. Final reference frontend clean install/build/aggregate, docs/diff
and an inert native walkthrough. Physical acceptance follows separately when
ECU power and current preflight are ready; gateway/analyser presence alone does
not authorize a capture or flash. LIN and second-channel support remain later
separate slices.

### Route verification receipt

The reference Node 24.21.0 / npm 11.19.0 clean install, `npm run build` and
`npm run test:frontend` passed on this branch. The initial idle-poll regression
failed before the fix. Actual-component tests cover navigation, shared API
admission discovery, draft retention, lost replies and passive-only mount.
Focused review found and closed unrelated project-error leakage and a pending
request hidden by navigation; both have regression coverage, including a delayed
Start followed by a lost reply. No backend or firmware code changed.

Native read-only acceptance passed in the isolated Cansim Batch Acceptance
process using this branch's frontend and the unchanged native backend from
`195e891`: Run mode selection, retained draft across Tickets, apply of read-only
`/dev/REPLACE-ME`, disabled access/Enable/Start/Stop, capture-only menu and legible
light/dark presentation. No grant, serial open, flash, capture or CAN action
occurred. This does not establish physical UI/MCP acceptance, continuous
recording, platform-wide accessibility or resolution of Classic incident #86.
Build/test logs are under local `target/cansim/c5-workbench-route/`.
