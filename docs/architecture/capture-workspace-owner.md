# Capture workspace runtime authority and evidence

Implemented application boundary, with shared native/MCP composition described
in the [capture guide](../user-guide/c5-capture-workspace.md). Neither the inert
document inspector nor virtual automation permission activates this owner. The
[policy contract](workspace-automation-policy.md) remains authoritative.

`CaptureWorkspaceHost` owns approval, replacement, disable, explicit fault review
and cooperative shutdown. It gives consumers `CaptureWorkspaceClient`, which
can inspect, start/stop under an existing grant, page evidence, export a collected
receipt and explicitly release it. Clients cannot obtain a host from this handle.
These Rust capabilities separate trusted composition, not OS users or hostile
in-process code. Native approval stays operator-only. The authenticated optional capture bridge
exposes client operations with intersected host/client physical scope; it cannot
approve access. Each bridge gets a revocable lease checked under the admission
mutex. Revocation prevents queued admission but does not cancel admitted work
or revoke the operator's workspace grant.

One mutex serializes grant changes and source admission. A trusted provider's
`start` must only validate, reserve and schedule the existing background owner;
it must never perform I/O or join under this lock. Scheduling and returned-handle
installation occur in that same critical section. Actual serial opening is in
the worker, so replacement always sees a handle to cancel even during a blocked
open. `C5CaptureSourceProvider` reuses the selected C5 profile and the host's
shared reservation registry. No new serial engine or provider fallback exists.

A scope contains a process-unique owner instance, workspace revision and grant
epoch. Loading/replacing a definition increments revision and epoch and disables
admission. Enable is a separate operator operation requiring the exact reviewed
definition, current scope and bench confirmation. Read-only refuses enable.
The confirmation argument is host-only; it is not a client permission token.

Start also requires the full target, next monotonic attempt ordinal and finite
1 ms..30 s lifetime. Wrong/stale/duplicate requests refuse before dispatch.
One-use approval is consumed at admission, before provider scheduling. Scheduling
or opening failure latches fault; it does not replenish approval. Until-revoked
still requires each explicit Start. Scope/ordinal counters are correlation and
stale-request fences, not authentication secrets.

Disable invalidates future Start/Stop without retracting existing worker actions
or asserting device Stop. The host can still request resource shutdown. Loading
or closing a workspace revokes and requests shutdown while retaining the old
attempt's definition and scope. Pane navigation has no owner operation. Dropping
the final host handle revokes and requests shutdown even if clients remain alive.
Cancellation follows the [background contract](gateway-background-receive-v3.md):
blocked I/O can outlive the requested lifetime; no thread kill or reset occurs.

Snapshot/receipt refresh passively observes faults and collects only a finished
thread. One in-memory attempt is retained until explicit release. Release refuses
while source collection or export is pending; it never deletes exported files.
A new Start refuses until release, preventing silent evidence eviction and the
old permanent retained-attempt limit. Source, close reason, Stop confirmation
and archive result remain separate. Export cannot restore source health.

Source errors or uncertain completion latch the original attempt, scope,
definition and bounded first-fault text. Reload, release and successful storage
do not clear it. Host review requires the exact fault attempt after collection
and release, and leaves permission disabled; a new enable is separate. The only
non-confirmed closure treated as benign is Stop observed before capture begins.
No recovery operation resets a board, retries a request or proves physical health.

## Offline composition evidence

The application tests cover load-disabled, read-only/invalid/stale/wrong-target
refusals, one-use failure, duplicate/revocation races and host-drop revocation.
The serial composition tests use the actual C5 selection and SDK-produced bytes
through the real worker: two admitted FD frames, explicit Stop, original receipt
export/reopen equality and subsequent explicit capture. Blocked opener replacement
retains the old lease and scope; failure survives reload/release; slow/failed
export does not change source health. Production unsupported-profile refusal is
checked before any source can open. Actual bridge tests additionally cover native/API snapshot and full-FD receipt
parity, export/reopen, physical flag intersection and deterministic queued Start
revocation. These software tests do not establish physical device identity,
wiring or reliability. See the integration receipt for native-rendering evidence.
