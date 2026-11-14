# Reworked workbench integration

2026-11-14. User explicitly authorizes integrating `codex/workbench-reset`
(708e518) into main (570baa5), then adding the optional ticket workflow.
The Jira work in `cansim-c5-fd-reference` remains preserved until this merges.
No hardware access, physical claims or live Jira action.

## Outcome and boundaries

Preserve the reworked Bench → Run interface, configured virtual nodes and
portable project support together with main's capture workspace, interchange
and ticket backends. Resolve additive registrations/exports and test catalogue
counts explicitly. Normal native startup uses `workbench-reset.html` with
pointer docking enabled. The older entry remains available through the explicit
`tauri.legacy.conf.json` until its remaining views have moved. Do not silently
copy project storage or grant access from another app identifier.

AI/API impact: retain all existing shared services and structured operations;
this integration does not create a second engine. Packaged MCP discovery and
workflow instructions are the next agreed slice with the optional Tickets tab.
The UI order will be Bench → Tickets (optional) → Run. No ticket is required
to start a virtual measurement or record. Human usability reviews should cover
an unfamiliar engineer, a daily user and an automation integrator performing
concrete tasks; record confusion and completion evidence, not invented user
endorsement. Agent reviews are distinct from actual human usability tests.

## Acceptance and evidence

| Claim | Check | Limit |
| --- | --- | --- |
| Normal launch displays reworked UI | red/green default-entry regression and native launch | no file migration or hardware |
| Both branches' operations survive | combined core/native/frontend gates; targeted integration review | no physical acceptance |
| Engineer can open the owned Door project and run it | native virtual open/start/lock/step, inspect original observation and stop | no real Jira or company ARXML |
| Sources and permissions remain explicit | existing wrong-owner, stale handle, release evidence and MCP tests | no new AI permission |

Deep lane: one bounded review of combined ownership/evidence and registrations.
Final core check, native tests/lint, reference Node frontend build/aggregate.
Historical branch receipts remain evidence for their original heads only.

## Integration evidence

Additive conflicts preserve both exports/registrations and both behavior sets.
A bounded independent read-only review found no P1/P2 issue in shared gateway
leases, closed-attempt archival/release or MCP capability admission. Native
walkthrough on the combined executable: portable Door preview/apply, Start,
Lock request #3 accepted, reply #7 (0x302, 02 00) decoded as Door.LockState=2,
100-ms step, repeated request #11 refused with last accepted #3, original
frame selection and Stop. Hardware stayed disconnected. This configured-node
profile explicitly reports no recording; the check does not claim otherwise.

The temporary app wrapper initially omitted its companion Examples folder.
A direct Documents preview then stalled in OS file access; restarted only the
idle owned test process and staged the unchanged example beside the app.
The packaged-folder flow then passed. No permissions were broadened and no
production source fallback was added. The distribution still requires its
companion examples; copying the executable alone omits these editable fixtures.

Default-entry test failed before changing startup and passed afterward.
Reference frontend clean install/build/full aggregate passed. Native tests
initially passed153/155: the two ticket fixtures included the older dependency
fingerprint. Regenerated from the real current producer, and both failed tests
then passed. The rest of the native code was unchanged. Combined MCP catalogue
checks passed after preserving all35 standalone-control /16 read-only tools.
Final core `cargo xtask check` passed, including389 Markdown documents. Native
all-target strict Clippy passed. Code checkpoint9102693 is the verified combined
tree (base570baa5); this receipt changes documentation only. The full frontend
aggregate passed, with the two regenerated ticket consumers rechecked afterward.
