# Jira Cloud ticket adapter foundation

Base 570baa5; branch `codex/jira-cloud-ticket-foundation`. Deep lane.
Outcome: import a bounded Jira Cloud v3 issue response into a local ticket,
retain original text/revision, and prepare a reviewable result draft through
native/MCP. Build the transport adapter against controlled HTTP fixtures, with
explicit read failures, bounded comment pagination, changed-ticket refusal and
one-shot uncertain publication handling. No live connection/authentication,
actual external write, Data Center, attachment fetch, prose execution or generic
scenario compilation. Jira text is data and never grants tool/hardware authority.

Application owns ticket snapshot/draft and publication state; outward Jira crate
owns v3 wire format and request paths. The transport port is injected and has no
production HTTP implementation until site/auth/callback policy is chosen. It
must bind one trusted origin, cap responses, enforce deadlines and never follow
redirects. This slice tests request/response composition with a strict fixture
transport, not a live HTTP/TLS stack. Offline UI/MCP parse supplied response text
and prepare only; no tool publishes or accesses a network.

Snapshot includes configured site label, exact key/id, updated token, summary,
raw description/selected acceptance field JSON, original response and SHA256.
Use key equality, refusing moved/renamed issues for explicit reselection. Limit
response to 32768 bytes, custom field to explicit `customfield_` digits, summary
512 bytes, draft text4096. No automatic acceptance-field discovery or flattening
of rich text into executable requirements. Content digest is original bytes,
not an atomic Jira revision/lock; freshness re-read before a future POST reduces
but cannot eliminate the remote concurrent-edit window.

A draft binds immutable snapshot and authored result text. Explicit one-shot
submission at the application port re-fetches and compares identity, updated and
content before one POST; any terminal outcome prevents replay of that draft.
No transport timeout/5xx/ambiguous successful reply is called published. No retry
on rate limit; preserve Retry-After as advisory. A fresh draft is not dedup proof
for an earlier uncertain write. Live publication UI/API remains JIRA2, requiring
a real site, auth, explicit review and uncertainty reconciliation.

## Acceptance / evidence matrix

| Boundary | Evidence and near miss | Non-claim |
| --- | --- | --- |
| Local snapshot → draft owner | Red-first tests: explicit approval, wrong origin/revision/content, single submit, uncertainty terminal | Atomic remote compare-and-swap or persistent dedup |
| Jira HTTP port → application | Strict owned fixtures: exact GET/POST paths, 401/403/404/429, malformed/oversized/mismatched issue, pagination bounds/duplicates and changed issue | Live server/TLS/auth support |
| Native/MCP → same offline import/draft | Shared DTO producer fixtures and actual bridge; unknown fields/invalid profile refuse; native frontend selection/error/stale handling | External publication or scenario verdict from ticket prose |

AI/API impact: covered for offline import/draft via shared operations. JIRA2
explicit gap: authenticated live import/comments and publication owner/UI/MCP
must be delivered together after auth/site decisions. Native walkthrough for
this new offline form; final core/native/frontend gates and one named read-only
review targeting unintended writes, uncertain-state replay and untrusted text.

Official wire references (checked 2026-11-14):
[Get issue](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issues/),
[comments and pagination](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-comments/),
[rate limits](https://developer.atlassian.com/cloud/jira/platform/rate-limiting/).

## Implementation checkpoint

Application owner and adapter composition tests pass. Source responses are
bounded at32768 bytes in the adapter and at16384 bytes in the common inline
UI/MCP route to bound duplicated MCP output. Native/MCP expose the single
`cansim_jira_ticket_prepare` operation for inspection and optional result text;
there is no publication command. The native owned-example loader is inert.
The response preserves original bytes and normalized selected fields. Exact
Cloud ADF description envelope required; unknown inner nodes remain data.

One bounded adversarial review found that `Clone` could duplicate a prepared
publication owner and replay its POST after uncertainty. Removed Clone; a
compile-fail regression failed before repair and passes after, alongside the
existing terminal-submit test. This closes in-memory owner copying, not durable
deduplication of separately prepared drafts. The general rule is recorded in
harness lessons learned. Final software/native walkthrough evidence follows.


## Workbench integration correction — 2026-11-14

The new form was wired into the legacy desktop shell. This does not establish
acceptance in the user's reworked Bench → Run interface, which remains on
`codex/workbench-reset` outside main. Preserve the shared backend/adapter/MCP
implementation. The selected product placement is a separate optional Tickets
workspace between Bench (setup) and Run (recording). Users can run and record
without a ticket. Ticket navigation must not create a run, open hardware, or
publish externally; UI and AI continue calling the same application services.
Native acceptance must exercise that integrated UI. The reworked packaged app
was opened and observed idle in virtual mode; no new Jira integration is claimed.

Final core validation currently fails an outdated tool-list expectation in
`mcp_contract` (new read-only Jira tool missing from expected names); native
full tests/lint and frontend build/aggregate passed. Resume from this checkpoint,
not by regenerating the owner/adapter or claiming the final gate passed.


## Integrated product scope — 2026-11-14

PR170 merged the reworked default workbench at7f25661. This branch now integrates
that base, retaining the Jira application/adapter implementation. Tickets is an
optional top-level workspace between Bench and Run; Local checks and Jira import
use the existing common operations. Views retain in-memory inputs/results when
switching; navigation never runs a check, publishes or grants access. Compact
neutral controls use the workbench theme, without a chat feed or decorative cards.

`cansim_workflow_guide` adds versioned inert guidance embedded in the executable:
workflow order, prerequisites, required tools, explicit examples, evidence and
stop conditions. Availability reflects the current exposed tool catalogue,
not live session readiness or physical permission. Attached client launch limits
remain narrower than host permission. Read-only clients can discover workflows
but cannot gain execution access. No generic workflow engine or prose execution.
The example tests call the actual imported ticket and isolated comparison tools;
a real stdio subprocess from a non-repository directory checks bundled discovery.

Additional acceptance: native Tickets navigation/owned Jira import/draft, no
implicit execution, input-edit stale-result clearing; producer fixture/frontend
checks; MCP strict arguments, read-only capability boundary and executable guide.
A bounded extension review covers discovery permission claims and retained UI
state, separate from the already closed publication-owner review.

Bounded extension review found no P1/P2 issue in guide capability projection or
Tickets navigation/retained drafts. Added a narrower read-only client against a
writable host regression; discovery must not advertise inherited execution.


## Integrated verification checkpoint

The effective-client guide regression passes: a read-only attached client sees
read-only availability even when its desktop host permits virtual execution.
The first test attempt omitted MCP initialized notification and was corrected
to exercise a valid protocol session; this was a test setup error, not a bypass.
The guide's shared-recording prerequisites also include Stop/Advance/actions
and inputs used by its instructions.

Reference Node24 clean install/build passed. The frontend aggregate passed
through every earlier group, then failed its final reset group on the obsolete
two-tab expectation. Updated it to Bench/Tickets/Run; the entire reset group
then passed, including the new retained-draft navigation test. All156 native
tests and native all-target strict Clippy passed. The integrated native test
executable built successfully. The full core `cargo xtask check` passed, including all tests/doc-tests and
392 Markdown documents. Its run took about12 minutes; it was continued because
this is the required combined integration boundary, without another broad rerun.

The final native Tickets walkthrough is pending because the Mac locked. An
unlock request is outstanding. Resume the isolated Cansim Integration Test
wrapper with the current C5-worktree Vite server on port1434; inspect the owned
Jira example, prepare a local draft, switch Bench/Tickets and check retained
inputs, then edit input and verify stale-preview clearing. No hardware or
account action. This is required acceptance, not covered by the browserless
component tests or the earlier legacy-shell walkthrough.


Final native attempt still reports the Mac locked. The owned Vite test server
is stopped for the pause; restart it from this branch on port1434 before the
walkthrough. The current integrated binary is staged in
`/tmp/Cansim Integration Test.app`. No physical application was opened.
The slice is a software-verified checkpoint, not ready to merge until that
explicit native acceptance completes. PR170/main7f25661 is already integrated;
this pending Jira slice does not undo or replace that new default UI.


## Final native acceptance — 2026-11-15

Verified the combined executable at code checkpoint `499c7c4` over main
`7f25661`: Bench → Tickets → Jira import; load owned DEMO-1 response; inspect;
prepare exact authored result text; observe original SHA256/update token and
Prepared locally / not published result. Returning through Bench → Tickets
preserves the selected subview and draft. Editing authored text clears the old
preview. Opening/navigation never started a measurement; footer stayed Ready,
Virtual mode, Hardware disconnected. No hardware, account or external write.

A native accessibility snapshot omitted the dynamically revealed ticket form
controls even though the form rendered and mouse interaction succeeded. Used
screenshot-based clicks to complete this walkthrough. `UI-A11Y-TICKETS` tracks
this separately; no VoiceOver or complete keyboard-accessibility claim. MCP
access and permission boundaries have independent passing protocol evidence.

All required slice checks are complete. This receipt updates docs only; source
and dependency tree are unchanged from the tested checkpoint. Ready for normal
PR merge under the agreed scope. Live Jira JIRA2 still requires site/auth choices.


## Next live lookup scope — 2026-11-15

The user selected a small read-only workflow: configure Jira server/account in
the tool, enter a ticket key, then show a brief title/status/description overview
and signal references. Match references against the workspace's loaded ARXML/DBC
where possible, distinguishing verified, ambiguous and unmatched names. Ticket
text stays source material; it does not define executable behavior by itself.
Expose the same lookup/result through the application API and MCP.

The user answered: deployment type is not known yet; keep setup configurable.
This resolves the design choice without selecting a live server. Plan a saved
connection profile with server URL, explicit deployment type (Not configured,
Cloud or company-hosted Data Center), and a compatible sign-in method. Saving
an incomplete profile must remain possible without connecting. Do not silently
assume Cloud or advertise Data Center support before its adapter is implemented
and tested. Credentials stay outside workspace exports and ticket/API results.

The current Cloud offline parser/fixture transport is not a live connection.
Next implementation should provide configurable profiles and read-only lookup
through the same UI/MCP application service, with explicit unsupported/incomplete
configuration results. Account-specific authentication and live acceptance can
wait until a real server is available; controlled fixtures can cover configuration,
lookup failures and response handling meanwhile. No publication or automatic
scenario execution is part of this scope.

Decision receipt: documentation-only update on base `0ddbd24`; no product
capability change. Acceptance is that the handoff no longer blocks on choosing
Cloud now, configurable setup remains distinct from implemented server support,
and the read-only UI/MCP scope stays intact. Validate with the Markdown and diff
gates; no source, native or hardware behavior changed.
