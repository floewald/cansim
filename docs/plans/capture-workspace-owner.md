# Shared capture workspace owner

Base c3a3abe (PR166), deep lane. Implement the runtime authority and evidence
owner behind C5-CAPTURE-OWNER. This independently testable application boundary
is shared by future native and MCP composition, not a second handshake engine.
Native settings/public physical tools are the immediately following integration;
this slice must not advertise them as available. No hardware action.

## Contract

One cloneable owner serializes all admission, grant and workspace transitions
under one mutex. Construction takes the host's existing physical reservation
registry and a trusted non-blocking source-provider adapter. The provider starts
the existing finite background worker; no serial I/O or storage runs under the
workspace lock. Production C5 adapter reuses C5ReceiveSelection. A supplied test
provider uses that same selection/worker with original SDK fixture bytes.

Loaded definitions remain disabled. Exact process owner instance, workspace
revision and grant epoch fence stale requests. Operator enable requires the
reviewed definition/scope and explicit current bench confirmation; never expose
this operation to an AI client. Read-only cannot enable. Every Start also names
the exact target and next attempt ordinal: duplicates cannot open another run.
Single-use approval is consumed before provider dispatch; provider errors latch
failure, not a refundable approval. Until-revoked grants permit only separate
explicit finite requests. Invalid/stale requests refuse before admission.

Disable rotates the epoch and denies subsequent admission, without claiming a
Stop or retracting an already dispatched worker. Replacement/closure revoke and
request resource shutdown, preserving the old attempt's immutable definition.
Only one retained attempt, with explicit release after collection; never silently
evict it. Release refuses while source/export is pending. Bounded history is
therefore reusable rather than a permanent eight-attempt lockout. Source faults
and any close with uncertain completion inhibit later Start even after settings
reload or evidence release. Recovery is host-only, requires the exact reviewed
fault and closed/collected source, and leaves access disabled; enable is separate.

Snapshot/page are passive (collect finished work and observe faults only), Stop
is scoped to the admitted attempt and requires its still-live grant. Resource
shutdown is host-only and always available for the exact retained attempt.
Revoked clients may inspect existing evidence but cannot send Stop. Export is
an explicit existing independent job; storage success never clears source failure.
No application TX, reset, retry, auto-campaign or physical reliability claim.

## Evidence and AI/API impact

| Boundary | Acceptance / nearest refusal | Still unproven |
| --- | --- | --- |
| Definition → live grant | Load disabled; read-only/false bench/stale review refuse; exact epoch after revoke/re-enable | Native approval presentation |
| Grant → source worker | One-use consumed before open; duplicate ordinal/wrong target/disabled refuse; concurrent revoke ordered before or after admission | Public MCP capability transport |
| Worker → evidence | Actual C5 selection and SDK bytes, confirmed Stop, archive reopen; old receipt identity after replacement | Physical wiring/device reliability |
| Fault/retention → next request | Failure persists across reload/release; reviewed recovery disabled; live/exporting evidence cannot release | Product recording catalog |

AI/API coverage: structured common owner operations and passive state provided;
native/MCP transport activation explicitly deferred to C5-CAPTURE-INTEGRATION.
No existing virtual permission is widened. Tests fake only external I/O and
storage, not the admission or protocol owners. Named adversarial review risk:
revocation/replacement or duplicate requests accidentally admitting another port
open; one pass or actionable P1/P2 findings, then stop. Red-first focused tests,
actual producer composition, strict lint and one full core gate before merge.

## Focused evidence

Nine focused tests pass: four application authority tests and five actual C5
adapter/worker composition tests. Strict affected lint passes. The named plan
review's dispatch-handoff concern is closed by explicit scheduling-and-handle
installation under one mutex; only the serial opener runs outside it. The
blocked-opener regression verifies replacement, retained original scope,
reservation exclusion, eventual collection and fault review. No second opener
or pending-dispatch queue exists. Final `cargo xtask check` passed (formatting, strict lint, workspace tests
and 377 Markdown files). Logs: `/tmp/capture-owner-{red,focused,composition,clippy,gate}.log`.
No native/HIL acceptance is claimed. Integrate, then C5-CAPTURE-INTEGRATION.
