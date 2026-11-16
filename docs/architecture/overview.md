# Architecture overview

## Goal

Keep CAN behavior deterministic, testable without a desktop UI, and independent
of a particular physical interface. The UI should be excellent at exploration;
it must not own capture, timing, or protocol truth.

## Current implementation boundary

Configured measurements now have one application-owned `SharedConfiguredRun`.
Native commands and optional attached MCP share the same `ConfiguredWorkspace`
adapter instance, including frozen portable bindings. Instance/run/revision
checks serialize mutations; admitted errors consume a revision and preserve
any original partial prefix. Passive reads do not advance time. The existing
AI bridge rechecks its lease under the configured owner lock and synchronizes
Disable there as well as at the motor owner. No lock is held across network I/O.
One terminal report is retained separately from active authority until the next
Start; old handles cannot control replacements. MCP returns bounded projections
and active observation pages. This is not recording or physical authority.
See [the configured owner acceptance](../plans/configured-measurement-preparation.md#authorized-usable-tool-batch--2026-11-15).


Version 4 configured benches add an explicit Classic/FD network mode, exact
standard-ID FD payloads and separate FD receive triggers. The canonical bus
retains frame form and flags through versioned reports, stopped-run archives,
historical queries and portable decoding. Versions 1–3 remain Classic-compatible;
v4 refuses legacy motor execution, physical bindings and authored scenarios.
See the [configured FD boundary](../plans/configured-measurement-preparation.md#configured-can-fd-nodes--2026-11-16).


The [offline Jira foundation](../user-guide/jira-ticket.md) keeps local ticket
snapshots and one-shot publication state in the application. An outward
`cansim-ticket-jira` adapter owns Cloud v3 JSON and fixed request paths through an
injected, host-bound HTTP port. No production HTTP/auth implementation exists.
Native/MCP expose only offline import and draft preparation through one shared
projection, with imported prose separate from executable scenarios. Live
publication remains an explicit future authority/integration boundary. The optional
Tickets workspace uses those shared operations without creating a measurement.
The executable embeds an inert, versioned `cansim_workflow_guide`; it projects
workflow availability from the effective connection catalogue and never enables
access or executes imported instructions. See the
[packaged workflow contract](../user-guide/packaged-ai-workflows.md).

The software-only [wire3 finite receive owner](gateway-receive-owner-v3.md)
adds explicit selected-profile discovery/capture/Stop, bounded original I/O and
immutable full-FD receipts with private post-close save/reopen. It reserves the
shared application connection before opening, has no retries or TX, and keeps
late/faulted evidence separate from readiness. The
[background operations](gateway-background-receive-v3.md) add non-blocking
lifecycle/status/pages and independent finite export jobs. A separately authorized
[twenty-frame physical receipt](../plans/c5-wire3-first-capture.md) now verifies
finite FD64 byte preservation; it does not establish long-running reliability.
The [configured C5 provider](../plans/c5-configured-receive-provider.md) resolves
explicit FD intent into that same worker. The separate
[finite capture workspace](../user-guide/c5-capture-workspace.md) adds native
settings and optional MCP access through one authority/evidence owner. Continuous
recording and physical acceptance of the integrated route remain pending.

The bounded [virtual project checkpoint](../plans/multi-network-workspace-architecture.md#definition-checkpoint-evidence)
validates a separate v1 CAN topology document with multiple networks, participants,
ports and explicit connections. A bounded isolated virtual probe composes that
topology into real virtual CAN buses and reports original observations and
per-port delivery counts; it does not execute ECU behavior. Existing motor
workspaces and physical authority remain unchanged. The local adapter and MCP
operations use the same application validation and probe.

The [virtual LIN tracer](../plans/virtual-lin-tracer.md) uses its own typed
header/response semantics and standalone virtual clock. Its bounded example
is exposed through one application report to the desktop and MCP. A separate
[CAN/LIN timeline example](../plans/virtual-can-lin-timeline.md) drives both
fixtures using the CAN session scheduler as a transitional coordinator, while
retaining typed protocol facts and independent local sequences. It is not a
general mixed project, recording, gateway or physical time correlation.

The virtual Analysis workspace can discover candidates in the host-configured
`virtual-motor` recording root after restart. A bounded worker scans names and
returns process-scoped handles; UI and attached read-only MCP use that same
owner. Listing does not establish profile or finalization: the existing reader
checks them on explicit Open and returns original facts or an error. Successful
refresh and root changes invalidate old discovery handles. Existing attempts,
worker/inspection limits and authority remain separate. The configured local
root is trusted storage; this is not a defence against concurrent hostile
filesystem replacement or symlinks inside artifacts. No physical capture,
arbitrary client path, replay or deletion is added.

The Rust core currently implements immutable Classic CAN/CAN FD frame values,
a session-wide virtual clock/scheduler, an append-only in-memory CAN journal,
virtual bus registration, and logical receiver delivery. A separate
`motor-v1` fixture implements a deterministic plant, local codec/ECU, and
virtual scenario; an application report and thin text CLI render its first
trace. The application also has a fixture-scoped, bounded observation-query
probe and an early Tauri/React desktop tracer for fixed virtual reports; neither
makes the in-memory journal a recorder or audit export. A separate generic,
read-only application projection now groups canonical virtual observations by
endpoint, typed identifier and frame form. It returns bounded latest raw frames,
exact observed counts within the supplied complete journal, excluded-observation
counts and explicit virtual-time age. It does not aggregate displayed trace
pages, infer ECU identity, claim physical completeness or classify live freshness.
The fixed motor session/workspace expose this model without owning its generic
semantics. The virtual Analysis table now receives its bounded snapshot with the
first trace page: full-journal counts do not change with loaded-page counts.
Raw latest references link to the shared local cursor; unloaded facts are
explicitly labelled, not fetched by selection. Exact decimal-string time/counts
cross the desktop boundary, and the browser uses integer age formatting.
Source changes clear old data and reject late old trace responses. This is a
completed virtual view, not a physical/latest-freshness monitor. Auxiliary storage is O(limit),
but scanning still depends on journal length: this is not an incremental
high-rate index. See the [latest-message contract](../plans/latest-message-monitor.md).
An identified virtual
recorder coordinator can retain bounded, ordered health evidence in memory. A
private local-filesystem adapter can persist a small, managed virtual recording
as integrity-protected one-fact chunks and report a clean local writer result
or an unclean verified prefix. It can decode that private format into bounded,
immutable historical-fact pages through an application-owned read-only
inspection service. This is not fixture re-execution, virtual or physical
transmission, a public format, a universal power-loss guarantee, or a
source-fidelity claim. The desktop has one deliberately restricted development
recording inspector: it opens only a host-injected private virtual fixture,
pages immutable typed facts through an application-owned cursor, and reports
artifact finalization versus an unclean verified prefix. A second fixed Motor
Bench view creates and reopens an explicitly `FakeGatewayTest` private snapshot
to render source-aware facts and a loss-segmented motor chart. A separate H1
panel accepts only an operator-entered serial port plus adapter/channel labels,
performs the receive-only capability handshake, and renders bounded typed facts
and a loss-segmented live motor chart. A separate H2 desktop panel can open only
an operator-entered port for the separately flashed H2 profile, request its
capabilities, and issue only an explicit Arm → one validated motor target →
Disarm lifecycle through the application-owned session. Its diagnostic view
separates controller outcomes, continuity-valid current status, retained
historical status, and a continuity-segmented device-time chart. Observation errors
latch the UI's new-command controls until a deliberate fresh connection;
Disarm is not treated as confirmed merely because the link failed.
The H2 receive-evidence presentation distinguishes a serial-open connection
from reported capability, retained raw CAN frames and fixture-decoded motor
status. Raw counts/last-frame references do not require motor-ID knowledge;
they describe only the bounded report, not freshness or complete capture.
The motor panel/decoder remain fixture-specific, not generic node monitoring.
See the [live tracking checkpoint](../plans/live-esp-tracking-checkpoint.md).
H2 serial reads now return ordered per-item evidence/errors rather than dropping
an already-consumed batch on its first error. Native intake attempts admission
of the entire batch before returning the first failure to the existing UI fault
latch. Adapter packet/control/read faults and desktop admission failures inhibit
new Arm/Move requests; later successful observation does not clear that state.
Internal write-error cleanup cannot clear the adapter's observation latch.
Explicit Disarm remains protocol-guarded and is not assumed after a failure.
These errors remain command/report diagnostics, not new durable raw fault facts.
See the [batch repair](../plans/h2-read-batch-evidence.md); it does not repair H3b
startup causes, add recording intake or prove physical fault recovery.
It has no raw-frame
editor, cyclic sender, automatic retry, or live-recording writer. The shared
application/USB/CAN/ECU target/status/Disarm loop has
[isolated HIL evidence](../../hil/fixtures/h2-guarded-target-2026-10-02.md);
native-window operation still needs its own walkthrough.
The motor-ECU firmware also has an optional, default-disabled servo output.
A portable command policy owns neutral-first activation and the initial reduced
target range; a separate ESP-IDF adapter owns PWM calls. CAN command acceptance
and the simulated motor-status bytes stay unchanged. PWM commands are not
measured shaft position, and gateway Disarm is not an ECU actuator-stop command.
See the [servo plan](../plans/h2b-servo-demo.md) for evidence and physical limits.
Cansim does not yet implement replay-as-simulation, a general recording
workspace, arbitrary artifact access, or generic physical transmission. See
[ADR 0007](../adr/0007-virtual-can-journal-and-logical-transport.md) and
[ADR 0008](../adr/0008-initial-discrete-virtual-time.md), and
[ADR 0009](../adr/0009-session-owned-virtual-scheduler.md).

The finite receive CLI can now optionally export its accepted physical prefix
after closing serial, using the existing application/private snapshot boundary.
Export capture is bounded to the format's 256 facts; refusal stops intake and
retains explicit source exhaustion rather than silently truncating. An offline
physical-snapshot inspection command renders application-owned typed pages.
This path writes only the receive-side capability request and has no CAN TX
authority. It is a post-run snapshot, not a continuous recorder or durability
during capture. A finite passive export and offline reopen have
[ESP evidence](../../hil/fixtures/passive-snapshot-2026-10-03.md), including
retained startup faults. The receive CLI permits at most two capability-only
retries before a valid report; it does not reset the decoder or retry control.
See the [passive capture plan](../plans/passive-esp-trace-foundation.md).

A separate inward-owned physical recording coordinator now defines bounded
fact intake, stop/drain/finish and a writer port. Admission is not persistence:
the coordinator reports queued versus sink-acknowledged facts separately.
Overflow latches failure and preserves the first refused append sequence;
uncertain writes cannot be replayed or reported as completed. Source loss
remains typed evidence independent of recording structural completion. The local
adapter now implements this sink with a separate private `physical-stream-v1`
container: at most 4096 facts, file-sync/read-back per appended chunk, explicit
finish and an immutable reader that recovers only a verified contiguous prefix.
Pending markers, gaps, corruption and unexpected trailing chunks prevent clean
recovery. Typed chunk serialization is shared with snapshot-v1, whose format and
inspection stay unchanged. Application capture now connects this sink to finite,
capability-only serial intake, persisting each fact before admitting the next.
Read-only stream analysis reuses physical-history paging and the motor projection;
unclean tails retain verified samples but cannot expose a latest value. Source
retention is unknown because this container does not store that field. Native
UI recording controls and high-rate performance remain open; file sync does not
promise universal power-loss durability. The application now exposes a finite
Stop boundary separately from explicit finalization, plus a typed in-memory
health snapshot combining application lifecycle, source/context, admission and
sink-acknowledged counts, the existing fact limit and first failure category.
Application refusal can report Failed even when the coordinator's non-mutating
source guard leaves its own state Capturing. Closed-state calls cannot overwrite
the first failure or turn a stopped attempt into a clean artifact. The existing
CLI's finish-from-Capturing remains supported; no file bytes or hardware
authority changed. The outer source owner can now report Open/Handshake/Read
failure through capture or an owned workspace attempt. This closes application
intake without inventing a bus/loss fact, preserves the first failure and
acknowledged prefix, and refuses finalization. Closed receipts cannot be changed
by a late source failure. The passive CLI uses this boundary, retaining detailed
transport errors and recovery paths. Source shutdown/join remains the outer
owner's responsibility; this is not a background desktop receiver. See the
[source-failure checkpoint](../plans/recording-source-failure.md).
Health is not persisted or a completeness guarantee. See
the [finite controls checkpoint](../plans/finite-recording-controls.md) and the
[recording lifecycle plan](../plans/physical-recording-lifecycle.md) and
[incremental writer plan](../plans/incremental-physical-recording.md), followed by
the [passive stream integration](../plans/passive-stream-capture.md).

The native Settings view now exposes an app-managed default recording directory
with a persistent override and explicit reset. Application policy owns immutable
absolute-path resolution; the desktop adapter owns OS path lookup, bounded
versioned preference I/O and DTO serialization. Preferences use a fixed file in
app-config, staged publication and a dedicated off-window-thread lock, not
session locks. Invalid saved preferences are errors, not silent defaults.
Reading/changing the setting neither creates capture directories, moves old
artifacts nor changes a running writer; future capture starts must bind and
preflight their selected destination. Browser preview refuses both commands.
Existing CLI destinations and fixed development inspection remain independent.
Native capture controls do not consume this setting yet. See the
[storage setting checkpoint](../plans/recording-storage-settings.md).

The application now owns a bounded
[finite recording workspace](../plans/finite-recording-workspace.md). Start
binds validated storage settings and an explicit physical-history source to a
process-local attempt handle. Record/Stop/finalize/status/reopen use that handle,
not paths supplied by a window. One Capturing or Stopped attempt can be open;
eight retained receipts are allowed, with explicit terminal-metadata forget and
no file deletion or automatic eviction. Application health governs ownership,
including failures that leave the lower coordinator Capturing. Creation errors
return the attempted recovery path without accepting a handle or promising a
readable artifact. Reopen is immutable prefix/finalized analysis; dropping the
workspace does not finalize. Handles/catalogs are not persistent, storage stays
finite and low-rate, and native recording controls are still the next boundary.

A [five-second ESP run](../../hil/fixtures/passive-stream-2026-10-03.md) proved
finite receive/store/reopen with 54 CAN frames and preserved startup faults;
it does not establish source completeness or high-rate performance.

A [2026-10-08 repeat capture](../../hil/fixtures/esp-stream-2026-10-08.md)
saved/reopened 58 Classic frames and one capability report without control.
A small committed original-byte prefix supports offline acceptance of raw
provenance, clocks, unchanged motor samples and damaged-copy recovery; the
extracted prefix has no finalization manifest and cannot expose latest status.
This is recording-derived test input, not replay onto the physical bus.

Both physical recording analyses now expose a shared bounded diagnostic read
model: full-artifact frame/TX/capability counts, typed concerns with raw-event
references, total/omitted concerns, source-retention knowledge and explicit
unavailable build/audit context. The last historical capability is distinct from
capability continuity at the verified tail; lifecycle/scope changes and concerns
invalidate that tail, as do unclean artifacts and exhausted retention. This
never means live freshness. Stream CLI inspection consumes this application
model rather than deriving diagnostic truth from UI strings or a displayed page.

The receive-side gateway session now distinguishes valid events before
capability, malformed payloads, request/scope/sequence rejection and serial
framing/CRC/length/size/envelope failure. These host-originated reasons carry
host receipt time and only the last known scope, never fabricated gateway
metadata. Rejection still cannot establish scope or advance the accepted
sequence. Snapshot/stream storage retains the reason; legacy `CorruptPacket`
facts remain opaque. H2 envelope/control failures still use their existing
error/latch path. See the [startup diagnostic checkpoint](../plans/gateway-startup-diagnostics.md)
and [analysis workflow](../engineering/diagnostic-analysis.md).

[ADR 0011](../adr/0011-explicit-gateway-capture-sessions.md) defines the next
gateway capture-session direction: an explicitly selected v2 Start/Ready/Stop
boundary, separate session identity and preserved old evidence/authority
dispositions. This is a [target contract](gateway-session-v2.md), not implemented
behavior. Existing v1 remains unchanged; actual C/Rust composition regressions
reproduce its fresh-host mismatch. See the [staged plan](../plans/gateway-session-v2.md)
before changing wire, runtime, recording or platform ownership.
Standalone [Rust/C v2 envelope codecs](gateway-packet-v2.md) now share synthetic
golden vectors, strict version rejection and bounded stream framing. Payloads
remain opaque; they establish no session readiness or physical facts and are
not wired to legacy serial/firmware runtime entrypoints.
The separate [session-control payload codec](gateway-session-payload-v2.md)
now validates discovery, Start/Ready, Stop/Stopped and typed refusals in Rust/C.
Shared synthetic vectors preserve scalar values and uncertainty; these messages
are not current-session admission or canonical TX/CAN facts. Session-tagged
receive-evidence bodies now have a separate [pure codec](gateway-evidence-payload-v2.md)
with explicit identity/form, source-loss knowledge and software-clock provenance.
The [guarded TX grammar](gateway-tx-payload-v2.md) now binds H2 requests to
capture/configuration scope, distinguishes known terminal from Unknown and
keeps rejected request scope separate from the evidence lane. Shared metadata
helpers keep RX and TX wire layouts aligned. Runtime/host/storage migration
remains open; no wire value is admitted as a current canonical fact or grant
by these codecs.

The opt-in [v2 RX runtime tracer](../plans/gateway-v2-rx-runtime.md) now owns a
four-entry production outbox and reserved control slot in portable C. It fences
old RX admission, writes old identity-tagged evidence before Ready/Stopped,
activates only after full local write, caches immutable scoped retries and
latches short-write/queue/clock/counter failures without clearing retained data.
TX/controller admission is unavailable. Actual C-produced bytes feed the pure
Rust admission component: pre-Ready packets remain bootstrap, matching Ready
sets a sequence floor, foreign/gapped/malformed current traffic faults closed,
and later healthy traffic cannot restore admission. Framing errors retain
host-only receipts rather than invented device metadata. This is neither a
serial/SDK binding nor canonical-fact/persistence integration. V1 is unchanged;
the device startup repair and guarded TX fences remain pending deployment work.

An opt-in [guarded v2 wrapper](../plans/gateway-v2-tx-fences.md) now owns that
same outbox and the existing H2 one-use/expiry policy. Full session/configuration
scope and final enqueue checks admit only the fixed motor target. Session fences
cancel pre-controller intent before Ready/Stopped; accepted controller work
instead blocks replacement and holds Stop pending until explicit known terminal
evidence. Unknown never retires it. Capacity/write failure retains that work and
faults closed, without an invented abort or retry. Explicitly selected Rust
guarded-evidence admission retains typed TX results on the RX horizon, checks
accepted/terminal correlation and Stop disposition, and latches Unknown. It
does not grant application authority. Default admission stays RX-only. Actual
C-output composition is software evidence, not an ESP/controller binding,
serial owner, durable audit, physical effect or deployed startup repair.

The opt-in [receive CLI tracer](../plans/session-v2-rx-cli.md) now provides a
finite application-owned v2 byte port/reservation, supplied-clock retries and
Start/Ready/Stop admission. Bounded original bytes, bootstrap, attempted writes
and admission receipts remain diagnostics, not canonical facts. Partial packets
begun before dispatch cannot establish scope later. An explicit RX-only ESP
profile binds the same C runtime to UART/TWAI and separate image manifests;
v1 defaults and desktop paths stay unchanged. Two separately authorized
[RX HIL runs](../../hil/fixtures/session-v2-rx-2026-10-15.md) prove first Start
and fresh-host-after-clean-Stop, not active takeover, power-on timing or guarded TX.

The [finite RX-v2 archive](../plans/session-v2-rx-recording.md) moves immutable
owner receipts inward and adds a separate bounded private file schema. Original
reads/writes, host clocks, bootstrap/framing/admission decisions and terminal
capture state survive offline reopen. Indexed CRC chains recover only a verified
prefix; file finalization is distinct from capture health/Stop. The actual-C demo
supports CLI save/inspect without hardware. This is post-close export, not live
durability, guarded audit, background/native migration or long-running storage.

The [incremental RX-v2 sink](../plans/session-v2-incremental-recording.md) now
reuses that typed codec under a distinct private stream magic. An application
recording facade appends settled owner records without owning a port or Stop.
Read-back/file sync precedes each acknowledgement; a pending sidecar prevents
finalization after uncertain footer/seal failures. Finish checks the byte-exact
recorded prefix against the closed receipt. Actual-C demo composition reopens
records while capture is active, then closes the source before explicit finish.
This remains finite synchronous low-rate software evidence: no hardware/native
recording, shared background worker, guarded audit or indefinite capture claim.

The separate [finite RX-v2 background owner](../plans/session-v2-background-rx.md)
now runs that same receive reducer on one application worker. Passive handles
query bounded original-evidence pages with reusable process-session cursors and
exact display omissions; they never poll a port. The outer owner retains its
reservation after worker/source failure until explicit join, with source close
first. Capture Stop is deliberate and distinct from resource shutdown; closed
snapshots retain historical phase, not current readiness or actuator-stop proof.
Its unrecorded start does not attach a recorder; neither path replaces native/v1
guarded owners or lifts the finite source-retention bound.

A separate [finite recorder worker](../plans/session-v2-recorder-worker.md)
now accepts bounded original records through a nonblocking FIFO, never a display
cache. Queue admission and sink acknowledgement have separate counts. Full
queues, oversized input, sink failure or panic latch recording failure without
retry or a fabricated finalization. Explicit finish closes submission, drains
the accepted prefix and passes the exact whole-attempt receipt to the existing
stream sink; close/drop without that receipt leaves recoverable incomplete data.
No status lock spans sink I/O or join. This worker alone owns no serial reader,
capture Stop or authority. It preserves
the finite format/source bounds, not indefinite intake or throughput guarantees.

The [recorded RX-v2 owner](../plans/session-v2-recorded-owner.md) now optionally
attaches that fresh recorder before source creation. Settled whole-attempt
records feed it directly; passive cache eviction cannot truncate the recording.
Recording failure remains distinct from source health and never triggers an
implicit capture Stop or fabricated CAN loss. Explicit source close/join releases
the connection reservation without joining slow storage. Only a subsequent
explicit recording finish can seal the matching closed receipt; source panic
or open failure has no receipt and cannot finalize. Close/drop leaves incomplete
data. This is software-only receive composition, not mid-session recording
intervals, guarded audit, native/HIL or long-running capture.

The [finite CLI composition](../plans/session-v2-recording-cli.md) now uses this
owner for synthetic `--demo --record` and explicitly selected receive-only
hardware recording. Storage preflight precedes the sole source factory. Capture
receipts are exported before file finish so diagnostics retain source truth
even if storage fails; create-new paths and pending recovery stay unchanged.
Software demo/reopen and [one finite HIL receive/store/reopen run](../../hil/fixtures/session-v2-recording-2026-10-16.md)
are verified; each new physical action still requires fresh preflight/authorization.
This low-rate run proves neither representative load nor indefinite capture. Existing v1
desktop, unrecorded v2 CLI and post-close synthetic archive remain separate.

An explicit [guarded-result observer](../plans/session-v2-guarded-observer.md)
now selects the existing guarded admission through that same finite host owner.
It retains scoped TX results alongside RX, propagates TX concerns into the
owner's first fault and preserves them through existing archive/page readers.
The default RX/background/CLI paths remain RX-only. This observer writes only
Discover/Start/Stop; observed grants/results are not host intent or TX authority.
Pending-command dispatch, mandatory audit barriers, firmware/native binding
and physical control remain separate work.

The application-owned [single-command correlation reducer](../plans/session-v2-command-correlation.md)
now matches one codec-valid prepared intent to its exact settled write and
scoped result, then Accepted to matching Terminal/Unknown. It retains original
host/device times, uncertainty and the first fault without granting permission
or sending bytes. Public result classifications are checked against their
packet; context-free refusals cannot complete intent. Actual C results also
pass through real owner intake, archive reopening and this consumer. Host
intent/audit persistence, dispatch ownership and asynchronous audit barriers
are separate from this pure reducer and composed in the checkpoints below;
an offline GrantObserved is never a live grant.

The approved [audit storage direction](../plans/required-command-audit-contract.md)
uses a compact mandatory companion independently of optional full traces.
The [finite writer/reader](../plans/guarded-audit-companion.md) now preserves
versioned host intent, exact dispatch receipts, original gateway evidence and
typed host decisions under audit-run/intent references. It reuses RX-v2 nested
record codecs without changing existing formats. Verified append ACKs are
opaque and process-writer-specific; reopen returns history only. Pending-marker
and footer validation distinguish incomplete/damaged prefixes from structural
closure, never motor stop or a complete command history. This synchronous
finite facade is not attached to a source. The
[bounded asynchronous worker](../plans/guarded-audit-worker.md) now hands off
copied entries without waiting for disk and exposes passive status plus sealed
submission tickets. Only an opaque ACK matching the actual writer, run, entry
index and exact canonical content proves that append; queue admission is not
persistence. First failure remains latched, including overflow or uncertain
storage. A late successful append stays historical without restoring admission.
Finish drains and seals; close/drop drains without inventing finalization. No
state lock spans sink I/O/join, although a hung sink can delay close. Worker
queues and retained receipts remain finite. The worker itself owns no source,
live grant, revalidation policy or sending API; the separate owner below adds
that composition. Native binding and HIL remain pending.

The separate [fixed guarded owner](../plans/guarded-v2-owner.md) now consumes
one healthy scoped guarded observer plus a fresh >=32-slot audit worker. Its
explicit Arm/target/Disarm methods stage exact intent; bounded intake
continues while storage is delayed. Only the actual entry ACK, idle/complete
parser boundary and fresh post-ACK scope/time/fault/audit/grant checks permit
its private sole writer. Original preparation, local completion and controller
results remain distinct. Audit faults inhibit new Arm/target without stopping
healthy intake or hiding in-flight results; deliberate protocol-valid Disarm
can retain an explicit unsaved gap. The compact <=32-entry cycle reserves
first results by kind and reports coalesced repeated/unowned results; full
bounded raw source receipts are separate. Stop/source close/audit finish remain
distinct, and source closure precedes storage join, including refused attach.
Default attachment retains the one-cycle contract. Native explicitly selects
the [WT3b2 growing repeated-cycle policy](../plans/python-defined-motor-workspace.md#wt3b2--growing-required-audit-and-bounded-live-command-history):
fresh distinct request IDs/grants and all prior outcome-audit ACKs before
re-arm. Current-cycle Disarm and settled controller work are both required.
One exact persisted CycleBoundary ACK permits retirement of active correlations;
keep last64 historical command snapshots plus at most3 active commands, with
exact display omissions. Never clear faults or reuse wire IDs. Late retired
results are unlinked audit evidence and fault, not renewed authority. Application
eligibility is projected by native/UI; passive byte accounting does not change
selection revision unless actual eligibility changes. The mailbox remains one
slot without the old finite-start eight-lifetime-admission limit.

Native command audit uses private `CSGAV002`, one growing file with explicit
64 MiB capacity, <=512-byte bodies and a bounded intent-link table retired by
CycleBoundary. Reserve worst-case40*(512+12) bytes before each Arm, excluding
an already reserved footer; normal capacity refusal leaves capture healthy.
Worker ACK lifetime follows ticket-owned slots, not an ever-growing vector.
Full-prefix readers/finish validate chain/references while retaining only a page
of at most128 entries. Sequential verification is not indexed-seek performance
or power-loss proof. V1 finite files/readers and the explicit32-cycle finite
owner remain compatible; the v1 whole-run reader refuses growing files. Source
release precedes storage finish/join. Representative long-run/load/HIL acceptance
remains pending; growing storage is not unlimited disk or control authority.
Default RX and observer paths remain no-TX. This is scripted-I/O/real-storage
software composition, not a guarded-image capability certificate, ESP/native
binding, representative load, indefinite capture or HIL control acceptance.

The separate [guarded ESP profile](../plans/guarded-v2-esp-profile.md) now binds
that same portable guarded runtime to one serialized UART/TWAI loop, with
pre-dispatch alert draining, fresh enqueue time and single-shot fixed-target
submission. It uses only the immediate hardware slot, avoiding the pinned SDK's
ambiguous error-after-software-queue-copy path. Known controller outcomes stay
distinct from source uncertainty; source failure invalidates permission without
erasing controller identity or inventing clean Stop. Unsent Unknown evidence
is retained in memory, not claimed delivered after failure closes ordinary
evidence writes. The [bounded source-fault diagnostic lane](gateway-session-v2.md#guarded-source-fault-visibility)
can report Failed without draining that evidence or restoring control; an
uncertain UART write still closes output. This repair has software fault-path
evidence and [healthy deployment/receive acceptance](../../hil/fixtures/guarded-discovery-repair-2026-10-18.md),
not on-device source-fault acceptance or proof of the original live fault.
Its explicit profile/configuration and source/hash-bound manifest cannot be
substituted by RX-v2, legacy H2 or fault images. This is software platform
composition; audited host selection/background/native and physical acceptance
remain pending. Existing RX-only and v1 defaults are unchanged.

The [guarded v2 background component](../plans/guarded-v2-background.md) now
consumes an already established audited owner on one worker. Passive snapshots
and bounded original-record pages never drive I/O; a one-slot, eight-admission
mailbox accepts only current opaque session/revision selections. Intake runs
before mailbox revalidation and the existing owner's final audit/expiry guards
still control actual writes. Ordinary status/display eviction does not revoke
a selection. Staged intent receipts are not persistence or controller outcomes.
Capture Stop, resource close/join and audit finish remain distinct. Source
closes before storage joins; the outer connection reservation lasts through
explicit source join, including failure. Unwind publishes closed uncertainty
before waiting on audit storage and never retries or fabricates Disarm.
Cancellation is staged, not a preemption of an in-progress poll/write. Setup/
deployment selection, adapter opener, native DTO/control composition and HIL
remain separate; finite source bounds still apply.

Its optional [whole-attempt trace attachment](../plans/guarded-v2-full-trace.md)
feeds original settled records, including the retained handshake prefix, before
display eviction. A fresh recorder must declare the same source/origin as the
required audit; storage is preflighted by the caller before source creation.
Optional storage health never substitutes for mandatory command audit health.
Trace admission close is nonblocking and leaves an unsealed recoverable prefix,
not a finalized mid-session interval. Successful finish needs the joined source's
exact whole receipt; worker uncertainty prevents that finish. Source join and
reservation release do not wait for optional storage, including source unwind;
rejected attachment closes the source before storage destruction. Schema and
finite limits are unchanged: no live reattachment or indefinite recording.

The separately selected [guarded v2 serial transport](../plans/guarded-v2-serial-binding.md)
accepts only typed capture controls and the existing fixed guarded request
grammar, forwarding original bytes with bounded reads and explicit I/O
uncertainty. Receive-only v2 still refuses every TX request; neither type
negotiates/falls back to legacy or certifies firmware. Shared serial mechanics
stay private to the adapter. Opening is explicit and follows ownership/storage
preflight, never discovery or a view query. This supplies a transport seam,
not native setup binding, an authority engine, a generic transmitter or HIL proof.

The [bounded offline page reader](../plans/session-v2-record-pages.md) now shares
one sequential integrity parser with full finite reads. It decodes every entry
but retains only the requested 1..256 record range, preserving whole-prefix
recovery and pending-footer semantics even when damage lies outside that page.
Application/CLI consumers use historical record offsets, not CAN-frame counts,
live cursors or device time. Memory is bounded by the page plus fixed entry
buffers; scan cost remains O(file). Existing finite formats/caps stay unchanged:
this is neither an on-disk time index nor long-running capture.

Separate opt-in fault-bench firmware now uses a portable finite policy at the
actual UART egress and motor status-publication seams. It damages one serial
observation envelope after capability and suppresses 20 ECU status intents
while ticks/heartbeat continue. Normal profiles inject nothing; compile checks
bind actual fault behavior to the selected build profile and forbid H2/servo
combinations. This is a bench fixture, not a generic domain fault engine or
automatic live-freshness diagnosis. See the [fault-bench checkpoint](../plans/hil-fault-bench.md)
for software evidence, selected two-scenario HIL acceptance and the recording
return point. Startup concerns remain separately open; fault-profile acceptance
does not establish native UI control recovery or a generic fault engine.

A pure Classic-CAN receive-intent model separately compares desired adapter,
channel and nonzero nominal bitrate against observed capability evidence.
Matches retain full scope/raw reference; missing evidence and mismatches have
distinct typed reasons. Neither assessment nor reading settings can open a port,
configure a controller or grant TX. Generic configuration, FD data-rate
negotiation and saved project bindings remain open. See the
[pre-UI foundation checkpoint](../plans/pre-ui-diagnostics-and-bindings.md).
These services support the next UI design discussion, not a universal adapter
framework or a fully implemented recording-health/automation system.

Read-only device listing now uses the application-owned `DeviceDiscovery` port.
It admits a bounded single-provider snapshot of opaque endpoints and optional
OS-reported USB metadata. The existing serial adapter implements enumeration;
`devices serial` renders it without opening or probing a connection. Empty,
failed, ambiguous and oversized results remain distinct. Candidate presence and
USB descriptors establish neither firmware identity, ECU role, CAN capability
nor authority. A future vendor provider can use the same inward port; Vector SDK
integration, automatic connection and persistent device bindings are not
implemented. See the [discovery checkpoint](../plans/read-only-device-discovery.md).
The desktop Hardware view now projects that service through a narrow Tauri
command and a provider-neutral candidate DTO. Only manual Refresh enumerates;
the blocking OS call runs off the window event thread without session locks.
Local inspection does not change an Operate port or authority. Refresh clears
the previous inventory/selection, and only the newest request can publish a
result. Discovery does not implement hotplug monitoring, persistent binding or
device configuration. See the [Hardware list slice](../plans/hardware-device-list.md).

The separate [CAN setup slice](../plans/provider-neutral-hardware-setup.md)
adds up to 16 process-local network/provider/opaque-endpoint/channel bindings.
Application-owned revisions and pure adapter-owned profile policies reject
stale intent, unsupported settings and exact channel collisions without I/O.
Backend limits are not observed device capabilities. Native configured Connect
resolves a revision-exact copy before the existing ESP guarded owner/storage
path; later edits cannot retarget that attempt. Its optional network label is
start intent, not firmware identity or a recording-format change. Vector/custom
providers remain unavailable; a simulated second provider verifies only the
software boundary. Explicit [local Save/Load](../plans/saved-can-bindings.md)
now persists only desired bindings in one bounded versioned app-config file.
Native blocking storage serializes publication separately from setup/session
ownership; application batch validation replaces the table atomically and
advances the current revision, never restoring saved authority or retargeting
running copies. No startup load or Connect occurs. Portable projects, device configuration, additional
drivers and concurrent physical sessions remain open. The conservative native
gateway lease and existing confirmation/authority/audit guards are unchanged.

## Ownership and dependency direction

The [target workspace tracer](../plans/python-defined-motor-workspace.md) now
adds a separate application-owned `motor-target-v1` virtual session. Validated
inert definitions feed its real fixture; Python runs only during explicit code
generation. The coarse `cansim-workspace-local` adapter shares bounded strict
local-file parsing between CLI and desktop, separate from imported definitions.
Native ownership serializes lifecycle operations, assigns process-local tokens
and refuses stale input/running replacement; file I/O stays outside that lock.
Bench renders its fixed version1 controls or a validated version2 ordered
button/value/indicator panel, requested versus raw-linked reported state and
last64 original observations. The explicit folder generator separates config
and panel entrypoints, supplying action/catalogue object references without
requiring imports; native loading never executes Python. Typed catalogue
bindings resolve from the exact native snapshot, not a UI cache or click echo.
The host owns lifecycle controls, units, provenance and fault/uncertainty text
outside the configurable layout. Operate now copies the validated optional
panel with the same immutable pre-first-Arm action map and reuses the plain
renderer. Panel buttons still resolve named actions through the existing
guarded owner, never through a new sender. See the
[panel slice](../plans/python-defined-servo-panel.md).
Start/target/Advance/Stop/New run are
explicit; reads and navigation cannot advance time. Passive current-owner
recovery repairs presentation after lost replies without granting any new
authority. Runs are bounded to60 s virtual time/256 commands, not continuous
real-time execution, physical control or durable recording.

The opt-in [WT4a cyclic tracer](../plans/python-cyclic-motor-workspace.md) adds
version3 with one named target signal and periodic motor command. Native
validation admits only the exact existing motor wire identity/layout. Panel
actions stage the latest input; periodic Input wake-ups use the same session
scheduler and receipt-eligibility batches preserve strictly-future plant ticks.
Versions1/2 keep immediate one-shot semantics. The bounded chart consumes
raw-linked status from that same snapshot, not a second simulation. Physical
action-map preparation refuses cyclic definitions. Managed virtual recording
integration, arbitrary codecs/rules and real-time pacing remain pending.

The [WT3a named-action bridge](../plans/python-defined-motor-workspace.md#wt3a--named-workspace-actions-on-the-existing-disconnected-actuator-bench)
copies a validated definition's two target actions onto an existing explicit
guarded attempt, before Arm. This changes neither virtual mode nor physical
permission: the actuator-disconnected preflight, single source, required audit,
one-use policy and failure latches remain. The repeated-cycle policy above
replaces native's old one-cycle lifetime limit, not its pre-first-Arm binding
restriction. Native rechecks the exact
attempt/displayed selection after lock-free file I/O; the map is immutable and
names resolve server-side into the existing target-intent path. A bound attempt
rejects numeric target bypass. Map provenance is process-local, not a new saved
workspace catalog/audit schema. Powered servo support remains separate.

Guarded panel values come from a constant-space application read model on that
same worker, before settled raw records are evicted. It retains the latest
successfully staged target (including canonical neutral), request identity and
preparation time, separately from the last exact supported AdapterBusCapture
status, raw index, capture scope and original device/host clocks. Requested
intent is not dispatch/persistence/controller success; received model position
is not measured shaft feedback. Receipt remains explicitly historical across
loss/fault/close, not freshness, continuity or permission. A new attempt starts
empty. This projection lives outside control's semantic authority comparison:
ordinary readout changes cannot revoke a displayed selection or clear faults.
There is no additional reader, poller, recorder or UI-owned evidence cache.

The application additionally prepares an explicit restricted growing-owner
attachment for the optional servo demo: only target500 until that exact
dispatched neutral command has a correlated ControllerSuccess, then400..600.
It preserves all grant/audit/fault/cycle barriers and survives live-history
compaction. A new owner starts neutral-required; no saved input can widen it.
This host state is not ECU receipt, measured neutral or a persisted preflight
receipt; ECU-only reset is not detected. Native selects this attachment only
for the separate complete servo preflight; the default stays disconnected.
Application validation owns GPIO/image-declaration completeness and copied
400..600 action limits. Native saves the operator declaration before its
opener and freezes it on that attempt. Canonical neutral500 and resolved
names use the same audited worker; powered numeric targets and pre-neutral
named aliases are refused. UI projects the actual attempt policy, not its
editable draft; no mounted/restored input opens or arms. Declarations and
controller success are not hardware/ECU/PWM proof. Physical acceptance stays
pending with the independent ECU guard and power/pinout/GPIO/cutoff preflight.

```text
Desktop UI / local automation clients
                ↓
Application services and workspace state
                ↓
CAN domain: events, clocks, filters, scheduling, recording, decoding

Adapters implement ports owned inward:
virtual bus | ESP32 serial | SocketCAN | vendor interfaces
```

- The UI requests commands and renders presentation data. It receives batched
  trace updates; it is never the recording pipeline.
- Application services own sessions, user intent, safety state, and workspace
  persistence.
- The domain owns canonical frame/timestamp semantics, deterministic simulation,
  recording/replay, and decoding.
- The domain's canonical history is a typed session journal: raw CAN frames are
  immutable values; observations, transmit lifecycle, controller state, loss,
  and audit facts remain distinct events. Decoded signals and UI rows are
  projections, not replacements for raw evidence (see
  [ADR 0004](../adr/0004-tagged-can-session-journal.md)).
- The implemented virtual slice keeps one clock and one in-memory journal at
  session scope, even when multiple virtual buses are present. A successful
  logical transmission yields one `VirtualBusMonitor` observation; receiver
  mailboxes are transport delivery, not duplicate trace facts (see
  [ADR 0007](../adr/0007-virtual-can-journal-and-logical-transport.md)).
- The session-owned scheduler advances only the one session clock. It orders
  fixture wake-ups by time, `Input → Plant → Publish`, and deterministic
  registration sequence; it does not model CAN wire timing (see
  [ADR 0009](../adr/0009-session-owned-virtual-scheduler.md)).
- The v1 CAN frame value has three application-usable forms—Classic data,
  Classic remote, and CAN FD data. Controller/wire facts remain separate typed
  journal entries; unsupported native artifacts are not hidden in a generic
  frame fallback (see [ADR 0005](../adr/0005-v1-can-frame-forms-and-extension-seam.md)).
- The domain owns the contracts (ports); adapters depend on those contracts and
  translate external systems into them. In Rust crate dependencies this points
  inward: adapters must not cause the domain to import serial or vendor details.

The eventual Rust engine is independent of Tauri and React. Tauri is the
provisional desktop shell, not an architectural dependency of the core.

The first [window shell](../plans/workbench-window-shell.md) separates
Hardware, Bench, Operate and Analysis navigation from session actions. Theme
and workspace state are presentation-only; visited physical tools remain
mounted when hidden so navigation does not invoke their connection cleanup.
Hardware/Bench editors, the W1-backed layout and independent detached windows
remain open. Future windows must share inward session ownership and label
their own live/historical sources; the shell's status strip is not a recording
health or transmit-authority read model.

The [native-entry composition](../plans/native-workbench-composition.md) now
combines the existing virtual report's chart, latest-message projection,
example summary and exact raw-frame inspector in the normal desktop entry.
It imports no prototype samples and changes no session/transport ownership.
Signal-list search/collapse is local presentation, separate from explicit
plotted visibility; 30-series readability is not high-load rendering proof.
Legacy native v1 and the deployed guarded-v2 gateway remain incompatible;
this visual integration does not bind the new hardware owner or recorder.

The subsequent [native guarded-v2 monitor](../plans/native-guarded-v2-monitor.md)
now explicitly binds that same audited background owner to a selected endpoint
and fixed Classic profile. It shares the app's reservation registry with legacy
H1/H2/recording, preflights a unique settings-bound directory before serial,
then creates scoped audit after Ready. Passive bounded DTO snapshots never
drive intake. Attempt tokens isolate lifecycle actions; native locks do not
span setup I/O, source join or audit finish. Failed handshake retains its whole
receipt; consuming attachment/spawn failure retains only the available prefix.
Capture Stop, resource close/join and audit finish remain separate deliberate
actions. No Arm/target/Disarm command API, optional full trace, live chart or new
physical acceptance is introduced by this first native binding. V1 tools stay
separately labelled, not automatically negotiated or substituted.

The [recorded command binding](../plans/native-guarded-v2-control-recording.md)
now maps an opaque displayed native selection to that worker's exact selection,
without refreshing authority at dispatch. Explicit actions return staging only;
correlated request/controller phases and both clocks remain separate DTO fields.
Native staging timeout latches uncertainty, retaining deliberate protocol-valid
Disarm. A view query/command failure latches new UI Arm/target for that attempt;
healthy polling does not silently restore those controls. Optional whole-attempt
storage is created before serial and attaches to the same source before any
command. Original failure prefixes remain unfinalized. Its health/admission
close/finish do not substitute for required command audit; source join precedes
either storage finish. No generic sender, new permission model or physical
acceptance follows from the native offline composition tests.

The [guarded-v2 chart binding](../plans/native-guarded-v2-chart.md) projects only
concern-free AdapterBusCapture records whose original packet and strict existing
motor-target-v1 codec agree. Loss/fault/ingress, scope and backwards-time
boundaries split historical connectors. The same bounded passive raw page feeds
the DTO; matching Ready's device origin is retained outside that page. Frontend
subtracts decimal-string clocks before numeric display conversion and reuses
the shared marker/step chart. Raw-row/point selection is local, with explicit
unloaded selection. No second source, chart-driven recording, live freshness or
measured actuator feedback is introduced; native HIL acceptance remains open.

An [opt-in native I/O diagnostic attachment](../plans/native-guarded-v2-diagnostics.md)
wraps that same raw guarded stream with the existing bounded `DiagnosticSerial`.
Create-new output preflight precedes serial. Capture remains memory-only during
I/O; failed setup or explicit resource join exports its original prefix after
source release, outside workspace/report/file locks. Passive DTO polls clone
only the small receipt, not captured bytes. Observer/export errors and visible
truncation stay separate from source health, optional trace, required audit and
permission. It adds no reader, protocol retry, deadline change or root-cause
claim; a new diagnostic physical attempt is separately authorized.

A manual [local support export](../plans/local-support-report.md) now copies
an allowlisted status projection from one owned closed native attempt, including
setup failure. Metadata is copied under the native lock, then bounded file I/O
runs outside it on a blocking task. Defaults omit endpoint/paths/raw bytes and
free-form errors; separate explicit choices add bounded unredacted serial text
and error details. Typed connection lifecycle metadata is reused in memory,
not imported from arbitrary JSON. Export neither opens/closes a transport,
finalizes recording/audit, changes authority nor uploads content. Create-new
private JSON and independent export errors do not make this a persisted attempt
catalog, generic crash collector, canonical trace or root-cause fix.

The implemented CLI and desktop probe follow the intended direction:

```text
cansim-cli / cansim-desktop → cansim-application → motor-v1 fixture → cansim-core
```

The CLI only parses arguments and renders a report. The desktop backend asks an
application-owned fixed-demo workspace to start a completed virtual session and
continue it by opaque session ID; it maps the returned presentation data and has
no adapter capability. The application layer owns the fixed demo operation,
bounded session continuation, and `motor-v1` observation-query probe; the
fixture owns motor meaning; the core owns raw CAN and deterministic virtual
time. The probes are documented in the
[T1.4 plan](../plans/virtual-trace-query-probe.md) and
[desktop-tracer plan](../plans/tauri-desktop-tracer-probe.md).

The application also exposes a fixed virtual project snapshot through
`MotorDemoSession::project_snapshot()`. Its bus/node identities come from the
existing fixture composition, its signal catalog shares the embedded DBC
import with the trace projection, and its time/state comes from the completed
session. Unknown selections return no object. Reading it cannot advance time,
consume trace cursors or authorize transmission. This is W1's read model, not
a saved user-project format, editable topology, live simulation or desktop
layout. The logical `motor-v1` Classic-command/FD-status profile is distinct
from the physical Classic-only `motor-target-v1` fixture; no physical bitrate
is assigned to the logical bus. See the
[workbench plan](../plans/workbench-foundation.md).

## Read-only browser visual preview

The desktop's explicit `--export-browser-preview` startup path exports bounded
completed reports from the existing application-owned virtual presets and exits
before creating a native window. An explicit `?preview=1` frontend bridge
allows only cached preset selection and four-row continuation; unsupported
requests are refused before native dispatch. Preview mode does not mount
physical operation components, and device discovery is unavailable. Normal
Tauri commands retain their existing application boundary.

The shared `EngineeringChart` consumes presentation series, not CAN transport
or a second browser simulation. Typed fixture-decoded position stays distinct
from imported DBC command samples. Each marker links to a raw sequence;
step/linear display connectors break at explicit segment changes, backwards
time or invalid samples. This first integration is the low-rate completed
virtual Analysis view; persisted signal settings,
native detached windows and representative-load rendering remain open. The
generated JSON is an ignored local visual aid, not a public interchange format
or network automation API. See the
[preview/chart plan](../plans/browser-engineering-chart.md).

H1/H2 receive views now use that same chart through a presentation-only
physical-sample adapter. Contiguous continuity segments are plotted separately
in append order; each uses milliseconds relative to its first valid device
timestamp, computed by integer subtraction before display conversion. Original
microseconds/raw references remain on markers. Reused segment IDs and backwards
clocks are not stitched, and time between segments is explicitly unknown.
Actual/target lanes describe fixture-decoded retained observations, not measured
shaft feedback, DBC/ARXML decoding or live freshness. Marker/raw-row selection
changes only a local cursor; polling, command authority and preview refusal
remain unchanged. Native ESP acceptance and high-rate rendering are still open.
See the [live receive-chart plan](../plans/live-receive-engineering-chart.md).

The shared chart now owns only local viewport state: sample-driven trailing
windows, frozen pause/resume following and fit-loaded-history. Physical charts
default to a 10-second segment-relative window; completed virtual Analysis
defaults to fit. Connector clipping does not create received markers or delete
retained raw data. Pause changes neither polling nor recording or authority;
silence does not advance the sample-time axis or establish freshness. See the
[follow-window checkpoint](../plans/chart-follow-window.md). This is unrelated
to the separately planned long-running recording milestone (M2a/R2L); the
existing physical capture remains finite.

Stacked charts keep fixed lane geometry inside bounded, keyboard-accessible
plot/legend scroll surfaces, with a minimum SVG width for narrow panes. Layout
scrolling does not discard samples or virtualize rendering; representative-load
performance remains open. See the [readability checkpoint](../plans/chart-stacked-readability.md).

## Native finite recording controls

The desktop now exposes the existing finite application workspace through a
dedicated app-managed controller. Blocking workers serialize recording I/O;
they do not use the hardware/session locks. Start snapshots the persistent
storage policy before acquiring the recorder lock. The UI sends no path, raw
event, port or source selector, and subsequent commands resolve only owned
canonical attempt tokens. Closing or hiding a view never stops or finalizes
the recording.

The first source is explicitly `FakeGatewayTest`: the same four Motor Bench
events, including an overflow fact, appended one at a time by manual Advance.
Stop closes intake, then Finalize seals the artifact. Reopen returns immutable
historical facts and segmented samples; writer finalization is not source
completeness or loss-free capture. Unknown retention remains unknown. Failure
preserves its first cause and successful progress without automatic retry.
Eight process-lifetime handles are retained; Forget removes terminal metadata,
not files. Browser preview refuses these commands. Live ESP intake, persistent
catalog/import and long-running capture remain separate slices. See the
[native controls plan](../plans/native-finite-recording-controls.md).

The application now supplies `BackgroundPhysicalRecordingOwner`, a separate
software-only receive/record service behind an inward-owned source port. One
worker creates its source only after storage preflight, reads outside the
workspace lock and persists bounded batches in order without UI polls. Status
is passive; a retained worker lease blocks replacement/reopen/Forget even after
source failure. Stop requests cancellation, drains the returned in-flight batch
and joins/source-closes before publishing Stopped; Finalize is a separate action.
Drop only closes ownership, never finalizes. Source/worker failure preserves
the first cause and verified prefix; process-local detail is UTF-8 bounded.
Host receipt time is relative to this worker's start, not a global device clock.
Idle pacing prevents busy-spin, but bounded source reads and slow storage still
govern stop latency. Panic handling requires unwinding; abort/process kill and
internal poisoned-lock recovery are not promised. See the
[background owner plan](../plans/background-recording-owner.md).

The receive-only ESP adapter now implements that source port with one bounded
read per poll, an initial capability request and at most two identical retries
before valid capability evidence. Native commands bind explicit port/scope and
Start-snapshotted storage settings to the background owner, expose passive
health and owned tokens, and keep Stop/join separate from Finalize. Source
errors retain staged, bounded process-local detail; idle/missing capability is
not readiness or completion. Reopen returns a bounded first raw page with an
explicit `hasMore`, not live history. A conservative app-instance gateway lease
is shared with existing H1 receive and H2 control: ownership is claimed before
opening and retained through explicit recording Stop even after source failure.
Serial/source closes before lease release; no ownership mutex spans I/O or join.
This is neither OS-wide locking nor multi-adapter support. Fake manual-Advance
controls and guarded H2 policy stay independent. Frontend recording controls,
shared live chart history, native-window and ESP acceptance remain next; no
second reader may feed the recorder's chart. See the
[native H1 binding plan](../plans/native-h1-recording-binding.md).

## Planned shared live-session follow-on

Application `ConnectionReservationRegistry` now provides bounded app-instance
ownership metadata for up to a configured 64 underlying resources. Distinct
host-resolved keys may coexist; duplicate keys and globally exclusive fallback
claims conflict atomically. Non-cloneable guards release only their resource;
poison fails closed. A key constructor validates bounded metadata, not actual
hardware identity. Host resolvers must reconcile aliases, including cross-
backend aliases; channels or duplicate USB serial values are not resource keys.
All entrypoints must share one registry; separate instances are not OS locks.
The existing desktop lease now delegates to this component using capacity one
and exclusive fallback, preserving existing H1/H2/recorder exclusion and close-
before-release ordering. Native multi-adapter maps, identity resolution and
shared duplex workers remain open. See the [ownership/stress checkpoint](../plans/connection-ownership-foundation.md).

The [shared-session plan](../plans/shared-live-session.md) records the approved
target: a single inward-owned duplex connection feeds independent passive
display and recorder paths while retaining guarded command policy. It is not
implemented by removing the current H1/H2/recorder lease. A bounded display
cache must not become a canonical recorder or an intake stop condition. The
existing H2 finite prefix and physical-stream-v1's 4096-fact limit remain in
force today; background H2 migration, complete durable command/audit evidence
and long-running chunk/index storage require the plan's separate checkpoints.
No new generic TX, adapter support or hardware acceptance is implied.

The agreed long-running recording direction separates trace-segment size and
stop/linked-next-trace policy from total run disk budget. Rotation preserves
run/source identity and boundary references; it cannot solve disk exhaustion.
Size accounting, reserved finalization overhead, format and recovery tests are
L1 work, not current Settings behavior. No silent rolling deletion is accepted.

The first [L1a byte-policy checkpoint](../plans/recording-size-policy.md) now
implements pure maximum-trace/total-run decisions with explicit stop or linked
continuation. It reserves old/new closure and opening/link costs and uses
non-wrapping arithmetic. Caller-supplied encoded costs include internal chunk
and index metadata; the policy performs no I/O or accounting mutation. This is
not enforcement by existing finite recorders, live-owner migration or a new
Settings control. User-selected limits will belong in Settings when a supported
recorder binds and enforces them; no production default is selected here.

The separate [segmented prefix store](../plans/segmented-recording-prefix.md)
now consumes that policy for create-new linked RX-v2 files. It retains bounded
writer state and reads at most256 selected records while verifying the entire
contiguous prefix sequentially. First-trace metadata and structural closure
are included in the trace/run budgets. Gaps, foreign segments and damaged tails
cannot reconnect later history; uncertain I/O latches without retry. This
checkpoint deliberately has no complete-run finalization: `run.pending` remains
even after segment closure, and no source summary/Stop is invented. The finite
live owner, native recorder, Settings and command audit remain unchanged;
producer-bound terminal commitment and bounded live intake were its next steps.

The [growing RX path](../plans/growing-rx-recording.md) now implements those steps
as an explicit application attachment, exercised by a runnable synthetic CLI.
After each source operation it drains settled original records into the bounded
nonblocking worker, then evicts display history independently. Source close
returns a compact count/content commitment and actual source summary, never a
whole-run Vec. V2 segmented files reserve terminal space and finalize only
after matching/reverifying that commitment and removing the pending marker last.
Failed source summaries remain Failed offline; optional size-limit or storage
failure does not stop RX. Source join releases its reservation before storage
join. V1 prefix files remain incomplete. Native/UI/Settings integration, representative rates and HIL
soak are not established by this paced software composition.

The existing guarded `start_recorded` attachment now also supports that growing
sink without another control policy or user-facing recording mode. It drains
settled raw batches only after consuming admissions and settling writes;
pending correlations and required command audit own separate bounded evidence.
The compact source receipt is a terminal summary, not full traffic history.
Trace limit/close/failure does not detach audit or stop source intake; required
audit failure still inhibits new targets. Finite command/audit bounds remain
separate (native now opts into the growing policy above). More than8192 synthetic raw-read records followed by actual
C-produced control replies verify composition, not representative CAN load.
See the [guarded growth checkpoint](../plans/guarded-growing-recording.md).

The [native size-policy integration](../plans/native-growing-recording.md) now
binds that growing sink behind existing guarded recording controls. Settings
persists checked whole-MiB limits/stop-or-linked behavior in version2; version1
folder preferences acquire bounded defaults without a write on read. One immutable
snapshot binds at Connect, before source open. Optional size-limit status remains
separate from I/O/source/audit failure. The owned inspector reads growing
directories or legacy finite files at exact u64 offsets,128 records per page,
off the event thread and without a source lock. Both retain sequential full-prefix
verification, not indexed-range performance. Native rendering, HIL and soak are
pending; legacy finite paths and fixed command/audit bounds are unchanged.

The [unrecorded monitor attachment](../plans/bounded-unrecorded-monitor.md)
now drains settled batches with the same bounded display path when native
traffic recording is off. Its compact terminal receipt retains actual source
state/counts, not a hidden whole-run journal. Evicted raw observations are no
longer available without optional recording; display eviction is not source
loss. Independent required audit, pending correlations and one-use control
permissions remain unchanged. Native opts into growing audit/bounded live command history; legacy
application `start`/finite recorded APIs
still retain bounded whole receipts for their existing CLI consumers. This is
an internal compatibility boundary, not another user-facing recording mode.

The optional [recording load probe](../plans/recording-load-probe.md) reuses RX
intake/storage with synthetic, independently timed bounded bursts and optional
host append delay. It measures source progress separately from optional storage
failure and sequential full-prefix page scans; it does not change production
state/permissions, create an index or establish physical/long-soak performance.

S1 now implements `LivePhysicalFeed` as an independent application display
projection of supplied typed physical facts. It keeps a rolling cache of at
most 8192 facts and returns pages of at most 256, with reusable empty-tail
cursors, stable process-local feed/append references and exact local display
omissions. Queries are passive and non-consuming; scope refusal and counter
exhaustion occur before cache mutation. Original events/clocks stay unchanged.
This feed performs no decoding, capability negotiation, control, transport or
storage I/O and is not yet wired into native H1/H2 or recording. Cache eviction
neither reports physical CAN loss nor extends the current finite writer.

The same feed now exposes a bounded historical latest-message projection,
grouped by gateway scope, capture point, typed CAN identifier and frame form.
Its counts describe observations in the retained cache, not complete traffic
or a whole-run total. Exact local evicted-fact and excluded-observation counts
remain distinct; raw references and both original clocks are preserved. Queries
do not consume trace cursors or change authority. Desktop wiring, live freshness
and whole-run indexing remain separate work; see the
[physical monitor checkpoint](../plans/physical-latest-message-monitor.md).

The existing finite native H1 receiver now publishes its accepted events into
that bounded display feed under the same serial owner. Its report includes an
exact latest-message DTO beside the first ordered trace page and motor chart.
The table keeps scoped identity rows stable, labels retained-cache counts and
does not fetch an unloaded raw row on selection. Connection-generation guards
refuse stale poll replies; poll failure does not hide explicit Disconnect.
This interim binding preserves the finite inspection limit and does not migrate
native ownership to S2/S4, enable H2/recording or add another reader. See the
[desktop monitor slice](../plans/desktop-physical-message-monitor.md).

S2b adds `LiveMotorH2State`: incremental capability, exact fixture status,
correlated controller result and first-fault state beside S1's bounded raw
cache and a bounded response display. Its Arm/Move/Disarm reducer is shared
with the unchanged finite H2 session; display eviction never restores authority
or stops intake. Accepted raw references precede lifecycle mutation. Full
scope mismatch, loss, bus-off, faulted health, unknown TX or reported transport
failure blocks new Arm/Move until a new state instance; protocol-valid explicit
Disarm remains available, without claiming physical stop. These are supplied
typed-fact tests, not an autonomous receiver, durable audit, native migration
or long-running recording. See the [S2b checkpoint](../plans/incremental-h2-state.md).

The [background duplex component](../plans/background-duplex-owner.md) now
owns a supplied H2 port on one application worker. Polls and existing guarded
Arm/Move/Disarm writes run outside view locks; passive raw pages and bounded
state snapshots do not drive intake. A bounded mailbox validates the live
session and checked authority revision on admission and after the next ordered
batch, before dispatch. Any per-item authority transition invalidates queued
intent, including a capability change followed by restoration in one batch;
ordinary status updates do not. A dispatch receipt is not a controller result
or ECU effect. Valid tails survive faults, without clearing the first fault.

Resource cancellation refuses queued work and drains the returned batch; source
closure and join precede reservation release. Closed snapshots retain history
but expose no current status. Shutdown is not confirmed Disarm or an operator
Disconnect substitute. Adapter poll/write deadlines must bound external I/O;
the worker cannot preempt a hung port. The component uses shared read-only raw
cache handles and checked counters, not unbounded history. Native H2 still uses
the finite path until a separate adapter/native binding; no recorder attachment,
new hardware proof or removal of the finite recording limit is implied.

The [ESP H2 binding](../plans/esp-h2-duplex-binding.md) now implements that
inward duplex port by reusing the existing serial codec. One poll maps one
bounded read into ordered observation/control/fault items; only the capability
request can repeat (two retries before a valid report), without decoder reset
or control retry. The explicit opener sets a 50 ms read timeout; total OS
open/write/flush deadlines are not proved. A separate opt-in terminal example
uses the background owner and a conservative reservation, starts receive-only,
and requires distinct explicit manual control actions. Its bounded console
evidence is not a durable trace or complete original-byte capture. Fault/dispatch
uncertainty prevents normal quit even if the enum remains Disarmed; finite
resource closure never fabricates Disarm or actuator-stop proof. Native paths
are unchanged. The [early HIL gate](../../hil/docs/h2-duplex-verification.md)
precedes S3/S4/L1; software tests do not complete it.

The bench now offers opt-in, receive-only bounded original-I/O diagnostics.
A transparent adapter wrapper observes the same owned serial reads/writes;
it retains exact read boundaries, offered request bytes, short-write progress,
write/flush errors and monotonic call times. Retention bounds stop only this
diagnostic prefix, with visible truncation, never ordinary intake or its fault
latch. Post-close export uses a create-new private text artifact; no disk I/O
occurs on the reader, and no second hardware owner is added. Observer/export
failure remains distinct from transport results. This is not a canonical CAN
recording, device-receipt proof, crash-durable capture, native integration or a
startup repair. See the [bounded diagnostic slice](../plans/bounded-serial-diagnostics.md).

## Automation API versus hardware adapter

The Rust gateway experiment additionally prepares optional, read-only
[first-fault diagnostics](gateway-first-fault-v2.md). Its pure codec and bounded
host collector preserve reason, stage, handler-clock availability and qualified
SDK/controller context without admission as CAN evidence or permission. The
explicit CLI pairs original I/O with historical JSON; default native/MCP and C
firmware support are not claimed. First-cause retention and a permanent output-
uncertainty fence are separate: a diagnostic reply cannot recover a source,
drain frozen evidence or retire controller work. On-device use remains opt-in.
An experimental same-open receive harness now uses an explicit consuming
application inspection seam to freeze the original source receipt and retain
port/reservation through one failure query. It suppresses capture retries only
in that selected harness and keeps source, diagnostic and export outcomes
separate in JSON. Default native/C/MCP behavior and wire grammar are unchanged;
offline actual-peer composition is not an on-device reproducer or fault fix.
An explicit `CANSIM_RUST_FIRST_FAULT=1` native option now uses that retained-port
seam only on discovery/Start failure, before releasing the original connection.
The production adapter enforces single-query uncertainty/correlation fences;
post-release private JSON and the passive native/UI DTO keep historical report,
source failure and export outcomes distinct. The R5 opt-in additionally inspects
an observed non-panic runtime source failure on the same owned connection and
can request schema2 reset/previous-boot RTC breadcrumbs. Default, healthy Stop,
ordinary close and Drop/panic paths remain unchanged. A healthy native opening now verifies
notRequested/exported rendering and source/save/reopen without a new reported
boot. Runtime collection and reset retention require independent hardware
acceptance; fault-reply rendering/on-device fault retrieval and physical MCP
support remain unproven/unsupported.

The [local automation adapter](../plans/shared-desktop-mcp-session.md) exposes
version1 bounded virtual-workspace operations through MCP stdio. Desktop/native
and an explicitly enabled private bridge hold the exact same
`Arc<Mutex<BackgroundVirtualWorkspace>>` facade around the sole
`SharedVirtualWorkspace`; the application owns lifecycle, instance,
run tokens, monotonic revisions and bounded call receipts. Attached mutation
uses compare-and-swap revision guards under that lock. Passive UI refresh never
advances time or clears a lost-mutation uncertainty latch. Standalone MCP remains
an explicit separate-owner mode; failed attachment never instantiates a fallback.

Desktop opt-in binds only127.0.0.1 with an ephemeral port and OS-random256-bit
bearer credential. Read-only default and virtual-control grants are fixed until
Disable/re-enable. Every dispatched shared operation checks the revocation
lease after acquiring the owner lock; Disable uses the same lock and joins the
listener outside it. No network I/O holds the owner. An admitted earlier call
may finish; queued/later calls cannot mutate after Disable returns. A client
detaching does not Stop the desktop's run. Private framing is not HTTP or MCP
HTTP; the attached MCP process forwards tools without owning another engine.
This is trusted-account local integration, not a malicious-same-account sandbox.

Strict raw argument parsers preserve duplicate rejection. Request sizes,
deadlines, authenticated replay identities, raw rows and receipts are bounded;
lost replies never cause automatic retries. Original virtual sequence/clocks
remain separate from decoded status and non-durable call receipts. No runtime
Python, client-selected files or physical capabilities are exposed. The
standalone owner remains memory-only. See the
[client guide](../user-guide/virtual-ai-automation.md) for setup/privacy/limits.

The [managed virtual recording extension](../plans/modern-mcp-and-managed-virtual-recording.md#approved-background-extension--2026-10-27)
moves that same engine owner to one background worker for storage-bound
Start/action/Advance/Save and immutable reader jobs. No disk I/O holds the
facade mutex. Admission reserves a revision and returns a frozen pending
receipt; completion reserves another. Passive inspection exposes the last
settled engine snapshot plus live job progress, not partial fake completion.
Only one job is active, no command queue exists, and even Stop refuses Busy
rather than pretending to preempt an OS write. Revocation checks admission
under the facade lock; already admitted work may finish after revocation.
Scope-mismatched/disconnected/panicking handoffs inhibit mutation rather than
instantiating a fallback engine or marking a file saved.

Desktop binds the Settings directory's `virtual-motor` root, never a tool path.
Eight process-owned create-new attempt handles,16 terminal jobs and4 immutable
inspections bound metadata. Pages use the existing application/local reader,
at most256 original typed facts, retained fixture profile and exact clean or
verified-prefix disposition. No replay or extra decode engine is introduced.
Stop freezes; explicit healthy stopped/completed Save finalizes. Partial write
progress is only a lower bound. Files survive process-local handles, but restart
discovery/forget and universal crash guarantees are not implemented. This finite
virtual store does not adopt physical growing-segment Settings size policies.

For the current managed virtual attempt, the shared application facade refuses
workspace replacement until an unsaved recording is saved or explicitly
discarded. Discard targets the exact run and revision, retains attempt files,
and abandons clean Save without claiming the attempt is finalized or fully
recoverable. UI and permitted automation share that decision; a failed Start
cannot silently create another attempt on the same run. This policy does not
change physical recording or grant hardware authority.

The first [dockable virtual workbench](../plans/dockable-workbench.md) keeps the
controller and recording reader mounted while CSS presentation order/widths
change. A native-adapter registry admits one fixed graphics window and pins it
to the selected application instance/session/token. Its passive entry bypasses
the main App tree and its fixture-startup effects. Native snapshots still come
from the same application facade; no simulation owner, decoder or recording
pipeline is recreated. The child has a fixed route/label and no additional
core capability permissions. Closing/re-docking affects only presentation.

Child data is explicitly last-settled evidence, not live-source freshness.
Replacement is detected on a subsequent validity read; observed invalidation
is irreversible for that view. The parent compares the entire detached source
descriptor before hiding its inline graph, so an older child cannot hide or
follow a replacement run. Only three pane roles/order/preferred widths persist,
not source identities, credentials or facts. Physical pane detachment, cursor
linking and monitor-geometry restoration remain separate work.

The approved [measurement-run policy](measurement-run-policy.md) uses normal
Start/Stop measurement with virtual, monitor-only and active-simulation modes.
An explicitly scoped active Start is the future deliberate arming action, not
Connect, capture Ready or permission per frame. Optional trace recording stays
separate from mandatory command audit. This is a target: current H2 one-use
Arm/Disarm wire/bench behavior and default v1/native paths remain unchanged.

These are deliberately different boundaries:

```text
UI / Python / AI client
        ↓ local structured automation API
application: workspace, signal definitions, sessions, safety, audit
        ↓
CAN domain contracts
        ↑ implemented inward by
hardware adapter: ESP serial | SocketCAN | vendor API | future interface
```

The local automation API will let an authorized client inspect Cansim-owned
project material—such as configured buses, supported imported definitions,
fixtures, scenarios, and safe actions. It does not infer what a target ECU
"uses" by inspecting the hardware adapter.

Conversely, a hardware adapter translates between Cansim's typed CAN contract
and a specific device protocol. Its capability report says things such as
Classic/FD support, bitrates, controller mode, timestamp provenance, and loss
behavior. It carries raw CAN frames, not motor signals, DBC meaning, ARXML
semantics, panels, or project policy. An ordinary automotive ECU only needs to
speak CAN; a custom gateway/interface may implement a Cansim device protocol.

## Protocol-family boundary

The domain has a small shared coordination layer for session lifecycle, virtual
clock ownership, event provenance, recording/audit integration, and passive
subscriptions. Protocol modules own their own semantics and adapter ports:

```text
shared session / clock / recording / audit coordination
             ├── CAN module: Classic CAN, CAN FD, CAN adapters
             └── future LIN module: LIN schedules, responses, LIN adapters
```

The shared layer does not define a universal frame, generic send API, or
protocol-neutral physical-transmit permission. It can carry a typed event's
operational metadata; CAN and future LIN retain their own frame/event models.
The UI may derive common trace rows for display without replacing canonical
typed data. See [ADR 0003](../adr/0003-protocol-family-boundary.md).

## Early guardrails

- Keep transports replaceable at coarse boundaries; do not create an interface
  per small type.
- Capture losslessly in the engine and render a controlled view of that stream.
- Treat imported DBC/ARXML and Cansim workspace configuration as distinct.
- Add a new external protocol only with a named acceptance contract and tests.

## Servo workbench project composition

The separate fresh desktop entry composes existing owners through a bounded
`ServoWorkbenchDefinition`, not a new engine. Version 1 `servo-workbench` JSON
contains one CAN network, controller/ECU labels, an optional typed gateway
binding, three presentation positions and a strict version 2 motor panel.
The local adapter rejects duplicate/unknown fields and limits the entire file
to 32768 bytes. Authority and preflight are not document fields.

The application derives a virtual workspace from that definition. A separately
named, optional `virtual_cycle_ms` adds only virtual periodic rehearsal; the
default is panel-driven. Physical binding validates the supported gateway
profile plus exact endpoint/network against the selected attempt and copies
only the panel/action definition before Arm. The existing guarded owner still
owns all source, audit, grant, neutral-first and reduced-range decisions.

The desktop's inert project catalogue creates new app-local versions; it never
opens a source or overwrites existing files. MCP `cansim_servo_bench_prepare`
uses the same parser/application validation and returns canonical project and
virtual input documents without file access. Physical provider validation is
performed by the native adapter; physical control remains outside MCP grants.
Both native preparation and this MCP tool accept an optional generated v2
workspace document (16 KiB maximum). Shared application composition replaces
name, presets, status period and panel, clears virtual periodic rehearsal, and
preserves network, participants, layout and gateway. Unsupported v1/v3 imports
fail explicitly. Desktop file selection reads inert JSON only; preview/apply
has no engine reference. Apply checks the preview's original draft before
replacing it and leaves the saved baseline and active-run copy untouched.
Original Python stays external and is never executed by open/import.
See the [servo workbench concept](../plans/servo-workbench-cycle.md) and
[workflow guide](../user-guide/workbench-reset.md) for boundaries and evidence.
The [wire3 portable receive runtime](gateway-receive-runtime-v3.md) now provides
bounded firmware-side capture ownership, full FD evidence and passive Failed
state reporting with first-fault retention. Actual C runtime transcripts compose
with the shared host owner and offline archives. SDK binding and physical
acceptance remain pending; this is not a deployed C5 product transport.


## Passive ASC interchange

The application owns the imported trace records and `CanTraceCodec` port;
`cansim-trace-asc` is an outward adapter using validated core CAN frames.
Automation/native composition roots provide it to the same inspect/export
services. Imported external frames retain source digest and line numbers and
are never fabricated into live session journal observations. UI/MCP share
strict profile validation and explicit export-loss acceptance. There is no
filesystem, engine or hardware mutation in these operations. See the
[bounded profile and non-claims](../user-guide/asc-interchange.md).


The sibling `cansim-trace-blf` adapter implements the application-owned binary
trace port. The common source-reference enum distinguishes text lines from
binary header bytes and decompressed container/object offsets; existing ASC
JSON retains source-line fields. Native BLF has no filesystem or hardware
access. Read-only MCP/CLI compose the same strict application service. The
[native file view](../user-guide/offline-trace-files.md) adds explicit file
selection and create-new save without changing imported evidence.

The separate `CaptureWorkspaceDefinition` holds saved identity, target and
physical-capture policy only. `cansim-workspace-local` provides strict bounded
JSON, with provider validation supplied by the composition root. The read-only
MCP/CLI inspector supplies the existing C5 receive provider; no adapter-specific
rate rules move inward and no parser constructs a live grant or source owner.
Native settings use that same codec under [the policy contract](workspace-automation-policy.md).

The [capture workspace runtime](capture-workspace-owner.md) supplies a shared
application authority/evidence owner, with a host-only approval capability and
client capture operations. The serial adapter implements its inward provider
port using the existing C5 selection/background worker. Native settings and
optional authenticated MCP capture use that same owner and host-managed archive
export. Per-connection revocation is checked under its admission lock; host
approval never becomes a client tool. Saved definitions never create authority.
