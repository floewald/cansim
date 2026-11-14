# Ticket reproduction through a workspace scenario

Status: approved direction, clarified 2026-11-14; not yet an executable general
ticket runner. The ticket supplies behavior and failure conditions. Translate
these into validated scenario rules, surfacing missing or ambiguous details
instead of inventing requirements. Start with the owned
[LOCAL-001 ticket](ticket-001-status-timeout.md) and existing ARXML importer;
neither Jira nor a company matrix is required. The importer already has bounded
Classic/FD, scaling/unit and named-value support. Broader AUTOSAR coverage
requires explicit importer support and representative inputs.

## One workflow for a human or an AI

1. Select the workspace and attach a ticket reference plus the observed symptom.
   Keep imported ARXML separate from Cansim-owned configuration and scenarios.
   Resolve exact network/message/signal identities and retain the definition
   revision/digest. Unsupported or ambiguous definitions stop validation.
2. Write an executable scenario with initial conditions, participating ECU/model
   versions, stimulus sequence, values, units, timing, duration and any controlled
   fault. Include the expected observation, tolerance/deadline and a precise
   failure predicate. Ticket prose alone is not an executable specification.
3. Validate and run virtually first through the same application services used
   by the UI and MCP. A model must implement the relevant behavior. ARXML defines
   communication data; it does not supply arbitrary ECU behavior or guarantee
   that a real hardware fault can be simulated.
4. Where supported and useful, execute the scenario on an explicitly selected
   HIL setup under its workspace policy and a current live grant. A receive-only
   grant cannot replay stimulus frames, command an ECU, flash or reset hardware.
   Physical application traffic needs a separately supported active-run profile.
5. Produce a local evidence report: ticket/scenario/definition/build identities,
   parameters and seed where relevant, run mode, selected target, original trace
   ranges, decoded assertions, recording health, clocks, actual completion and
   verdict. Keep expected failure, reproduced symptom, symptom not observed,
   setup failure and inconclusive/missing evidence distinct. A clean bounded run
   does not prove an intermittent defect fixed.
6. Save the validated scenario as a regression test. Rerun it on a changed build
   and compare equivalent evidence. Publishing reports or modifying an external
   ticket is a separate explicit action, not part of capture authorization.

## Delivery order and first acceptance

The user prioritizes work with autonomous, falsifiable acceptance first, then
other independently implementable work, then work requiring joint access or HIL.
C5 integration is not a prerequisite for an offline ticket runner.

1. Implement LOCAL-001 using the existing virtual engine and supported ARXML.
   Prove the intentionally faulty case, corrected case, exact-deadline near miss
   and missing-evidence verdict through one structured UI/API operation. Link
   assertions to original evidence; charts alone cannot prove frame absence.
2. Add native ASC import/export and trace inspection, then a bounded BLF profile.
   Test real writer-to-reader composition and an independent implementation,
   malformed input and explicit export losses. Follow the
   [interoperability direction](../compatibility/vector-interoperability.md).
3. Finish C5 workspace/UI/MCP composition under its separate
   [hardware policy](../architecture/workspace-automation-policy.md), with offline
   source faults, cancellation and recording regressions. Physical acceptance
   remains separate. Add bounded scenario batches and report comparisons once
   a single verdict is trustworthy; no retry-until-success loops.
4. Implement a native Jira adapter against controlled HTTP fixtures: import a
   ticket into the same local representation, prepare a result for explicit
   publication, and exercise denied access, pagination, rate limits, changed
   tickets and uncertain writes. Live authentication and integration acceptance
   require a real Jira site later. Cloud and Data Center are distinct profiles.
5. Joint acceptance later: representative company matrices and CANoe project
   versions, actual CANoe roundtrips, Jira credentials/admin policy, Vector
   Windows hardware and any scoped physical stimulus. Do not label fixture-only
   checks as this acceptance.

## Implemented bounded foundation

LOCAL-001 single runs and [bounded profile comparisons](../user-guide/local-ticket.md)
now use the shared application path through native UI and MCP. Native ASC/BLF
interchange and C5 workspace capture composition are integrated. Batches select
up to seven owned cases, run each side once, preserve original reports and keep
inconclusive distinct. This is not arbitrary ticket compilation or comparison of
historical builds. The [Jira foundation](jira-cloud-ticket-foundation.md) adds fixture-backed
adapter tests and shared offline native/MCP import/drafts. Live site/authentication
and representative external artifacts remain joint work.

## Native Jira direction

Jira is an optional application adapter, not the ticket/scenario engine and not
a required account. Local ticket files must remain fully usable without it.
Import identity/revision, description and selected acceptance fields, retaining
the original text separately from the validated executable scenario. Read only
selected attachments; do not fetch arbitrary links from ticket prose or treat
external content as instructions granting tools or hardware access.

Jira Cloud exposes issue and attachment operations through its
[REST API](https://developer.atlassian.com/cloud/jira/platform/rest/v3/).
Atlassian recommends OAuth 2.0 authorization-code grants for external
integrations; choose credential/callback handling for a desktop application
before implementing authentication, never embed a shared client secret.
Keep credentials outside workspace exports. Reports/comments/attachments and
status transitions are explicit external writes, separate from running a test;
uncertain writes must not be automatically duplicated. UI and AI use the same
adapter operations and access checks. The offline import/draft and controlled adapter are implemented; no live Jira
connection exists yet. See the [offline guide](../user-guide/jira-ticket.md).

AI/API impact: these are planned shared application operations, including
configuration, scenario authoring/execution, analysis and supported hardware
control. Hardware authorization is an additional boundary, not a permanent
AI-only restriction to capture/read-only operation.

This extends [ECU evidence and replay](ecu-record-and-replay-direction.md):
historical playback, scenario reproduction and deterministic software execution
remain distinct. Automation may make an experiment repeatable; it cannot prove
an unknown root cause merely by running it many times.
