# Shared finite wire3 background operations

`BackgroundRxSessionV3Owner` runs the existing [finite receive owner](gateway-receive-owner-v3.md)
on one thread. Both desktop and API providers must use this application boundary;
there is no UI-owned handshake, alternative receive engine or transmit permission.
The [slice plan](../plans/c5-background-receive.md) records acceptance and the
remaining native/provider composition work. This layer performs no discovery or
physical opening unless its explicit source factory is supplied and started.

## Ownership and operation boundaries

Start takes a validated owner config, a shared connection registry, explicit
1 ms..30 s maximum lifetime, one source factory and monotonic protocol clock.
It reserves ExclusiveFallback **before** scheduling the opener, then returns a
worker owner. The lease is transferred into the finite owner without re-claiming
it. A blocked opener/read/write does not hold the view lock or the caller thread.
All native physical paths must share the registry; it is not OS-wide exclusion.
The concrete adapter still has to bound blocking I/O.

`handle().snapshot()` and `page(cursor, limit)` are passive. Pages contain at most
256 original/classified records; append-only offsets remain stable. A fresh
process-scoped session ID rejects foreign/future cursors. The finite config's
record and byte caps remain in force: there is no display eviction or hidden
unbounded stream. Each published write is settled after its owner operation,
never exposed as a mutation of an earlier page. Snapshot phase is the latest
published observation, not a synchronous acknowledgment of a queued request.

`request_stop()` requests one protocol Stop when Capturing. Observed before
capture, it closes resources instead of proceeding to a new Start. Shutdown wins
over Stop and requests resource closure only. These are cooperative requests:
one already-entered owner polling step may consume bytes and dispatch its control
before the worker observes cancellation. For example, cancellation during a
Report read can leave an already-granted Start uncertain. It cannot retract a
write. No next step, retry or implicit recovery is allowed after observation.
Stop write and the following read are separately fenced, so Shutdown/expiry
during that write prevents another read and cannot invent confirmed Stop.

Maximum lifetime uses host wall-clock elapsed since scheduling; the protocol
clock retains its existing independent receipt/deadline semantics. Expiry closes
without an automatic Stop. A blocked system call may outlive this bound; there
is no thread kill, board reset or physical-silence guarantee. Close reason,
source receipt state, Stop confirmation and source fault remain separate facts.

`collect()` only joins an already-finished thread and is idempotent. The port is
dropped before closed status is published. The parent's reservation persists
until collection. Dropping the owner requests shutdown without joining a live
thread; the detached worker retains its own lease through opener/port teardown.
A stale live handle cannot affect a successor. Panic is reported as worker
failure with no fabricated final receipt; already-published pages stay historical.

## Independent archive operation

After collection, `export(path, source)` starts one explicit export job for that
owner. Its status is Writing, Complete or Failed; status and dropping the job
never join storage. The worker owns an immutable receipt, without a connection
lease. `export_with(writer)` is the same test/adapter seam: success means that
writer completed its durability contract. A failed or panicked writer cannot
change source health, restore authority or silently retry. A partial destination
may remain; no automatic cleanup occurs.

The default export uses the existing private CSRXV301 writer: create-new path,
full validation, sync and read-back; an existing file is refused. Source fault
and unconfirmed Stop are preserved, even if the file itself completes cleanly.
The archive stores the source receipt, not the separate background close reason
or export-job state. Clients retaining run metadata must keep those separately.
Reopening is historical only. No live journal, prefix salvage, streaming beyond
finite caps or product recording catalog integration is added here.

## Shared client sequence

1. Explicitly select/preflight physical target (or a synthetic test source),
   construct config/fresh nonce, then start the shared owner.
2. Poll passive snapshot/page while the worker owns all serial I/O.
3. Request Stop, then inspect until closed and collect non-blockingly. A request
   acknowledgment is not Stop confirmation; inspect the source receipt.
4. Start export of that closed receipt and poll its separate status. Retrieve
   original history through the existing archive reader.

Tests drive actual C5 SDK-produced Report/Ready/FD64/Stopped bytes through this
worker, then export and reopen the same receipt. Lockstep fake I/O covers early
cancellation and cancellation inside open/read/write/Stop, retained lease/drop,
foreign cursors, worker panic and slow/failing/panicking storage. No physical
reliability, UI rendering or public MCP transport acceptance follows from these
application tests. The next named slice supplies the native provider/tool/UI
composition; virtual remains the default environment.

## Configured C5 composition

`C5ReceiveSelection` in the serial adapter resolves one exact network and setup
revision into immutable endpoint/channel/profile intent. Its distinct provider
key `esp32-c5-wire3-rx` accepts channel 0, 500000 nominal and 2000000 data bit/s.
Classic bindings retain no data rate; guarded-v2 rejects FD bindings. Validation
is configuration-only, not proof of connected firmware, identity or permission.

Explicit production start uses a fresh correlation nonce, monotonic clock,
750 ms intake settlement, 1500 ms reply deadline, 8192 records and 262144 raw
bytes. The caller supplies a maximum lifetime and the same reservation registry
used by other physical providers. Start revalidates the copied profile and
claims the lease before its single opener; no retry, reset or protocol fallback.
Later setup edits cannot retarget the copy. The handshake still validates the
observed device profile. Nonces correlate replies; they do not authenticate a
device. An injected-source entry point exercises this exact composition offline.

The [native setup/editor](../plans/c5-native-fd-configuration.md) now preserves
optional FD data bitrate through its strict DTO and version-1 storage: Classic
omits the field; older readers reject FD-bearing files. Configuration registers
both providers but does not activate C5 capture. The legacy native Connect
resolver still accepts only guarded-v2, and its UI refuses C5 explicitly. Public
C5 UI/MCP capture must add explicit physical scope rather than reusing virtual
control permission or routing FD into the Classic owner.


## Recorded extension

The original finite API and CSRXV301 archive remain unchanged. Explicit
`start_recorded` instead drains completed owner batches into a bounded (256-record)
writer queue and retains at most 8192 live records with absolute cursors. No disk
I/O holds a source/view/workspace lock. The generic owner’s maximum explicit lifetime is 24 hours; the production C5
provider restricts it to its current firmware limit of 30 seconds. Lifetime
expiry still closes resources without automatic protocol Stop or reconnection.
The source keeps its existing bounded per-operation parsing and original-byte
limits. Draining occurs only between completed operations, never midway through
a write whose outcome could still change.

A dedicated writer produces CSRXV3S1 incremental files with ordered checked
entries and a source-bound compact terminal commitment. Recording failure or
budget exhaustion seals an incomplete prefix and leaves reception independent.
Source close releases port ownership before asynchronous writer finalization.
Status distinguishes submitted, acknowledged file writes, finalization, failure
and budget exhaustion; acknowledgement is not per-record durable sync. Live
cursors older than `first_record` fail explicitly. Null starts at the oldest
retained offset. Complete history is in the file, if recording stayed healthy;
a rolling suffix never becomes a complete finite receipt.

The strict reader uses bounded memory and verifies the whole prefix before
returning a bounded page. Its time is proportional to file size: hosts must run
historical file queries in background jobs, not under the workspace lock. The native/MCP saved browser uses bounded background catalogue/page jobs
separate from the live page API and source authority.
