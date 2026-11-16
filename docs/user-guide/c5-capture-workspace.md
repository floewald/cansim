# C5 capture and recording from the desktop and MCP

**UI route:** in the default workbench, choose **Run → Capture**.
This view has separate capture settings and status; its Capture menu does not
save the motor project. The optional legacy shell still exposes the same
component under Bench → Physical C5 capture workspace. Each native process has
its own runtime; opening either view grants no hardware access.

This separate capture workspace uses the same application owner for native and
AI operations. Choose Short capture for a finite receipt or Recorded capture for incremental
recording. This is separate from the Classic servo Connect route. Software composition tests use actual SDK
fixture bytes. One physical twenty-frame FD64 capture through the shared desktop/
MCP owner, visible in this Run view, passed with confirmed Stop and strict archive
reopen. See the [bounded receipt](../plans/capture-workspace-integration.md#shared-desktopmcp-physical-acceptance--2026-11-16); this is not continuous capture or a reliability qualification.

The action strip keeps Refresh, Limit, Start, Stop and Save together. Target,
channel format/rates, access state and capture outcome stay visible. Workspace
settings, diagnostics/access and AI connection details expand on demand; **? Help**
provides keyboard-accessible explanations. Faults and uncertain replies remain
visible even when those sections are closed. Enable still explicitly confirms
the adjacent bench review; changing the layout does not grant permission.

## Prepare settings without opening a device

In **Run → Capture**, expand the capture settings. Loading the view only
reads state. Enter the workspace identity, display name and reviewed endpoint,
or load the [owned example](../../examples/capture-workspace/c5-receive.json).
The example's `/dev/REPLACE-ME` is deliberately not a device choice. This profile
supports C5 channel 0 at nominal 500,000 bit/s and data 2,000,000 bit/s.

Choose Read-only, One capture per approval, or Selected channel until revoked.
**Apply capture settings** installs the definition with access disabled. **Save new
workspace…** writes a new file through the native picker; cancellation writes
nothing and an existing file is never replaced. The strict 8 KiB JSON contains
policy and target only, never a live grant, credential or retained receipt.
Loading it later does not restore approval. See the
[definition format](capture-workspace-definition.md).

## Deliberately capture and preserve evidence

Before physical use, follow the [bench procedure](../../hil/README.md) and review
the exact provider, endpoint, channel, both rates and current bench state. A
matching port name alone is not device identity. With a non-read-only policy,
**Enable capture** grants access to that reviewed definition.
It does not open the port. **Start** is a separate operation.

Short capture has a maximum lifetime of 1–30,000 ms from scheduling, including
opening and handshake. Recorded capture uses the provider’s advertised limit, currently 30 seconds for C5 firmware; the UI uses seconds. Request **Stop** while capturing, before that limit expires.
The limit closes resources without inventing a confirmed device Stop. Blocking
OS I/O may outlive cooperative cancellation; this is not an emergency stop.
Receive operation may ACK CAN traffic; it is not electrically silent listening.
No application CAN transmit, motor command, reset or flash is exposed here.

Status separates source phase, received frames, resource closure, confirmed
protocol Stop and archive completion. **Read next evidence page** pages at most 32 original
records. Raw read/write bytes and outcomes remain separate from parsed frames;
frames with admission concerns are labelled rejected/concerned, not accepted.
Device microseconds describe software observation, not wire time. Host
microseconds are a separate clock; do not subtract the two as latency.

For Short capture, after source collection, **Save** starts one background export.
Poll its status; only `complete` establishes that writer's successful receipt.
The destination is host-managed application data under `capture-recordings`,
with a random run directory and create-new `.csrx` file. It uses the existing
private CSRXV301 format and strict write/read-back checks. An archive can preserve
a source fault or unconfirmed Stop; successful storage does not make capture
healthy. The snapshot's path identifies the attempted destination even on failure.
No automatic retry, overwrite or partial-file deletion occurs.

Under **Diagnostics and access**, one attempt stays in memory until
**Release in-memory receipt** after collection
and any export job finish. Release removes that in-memory receipt, not saved
files or a fault latch. Export first if you need it. A new attempt requires
release; one-capture policy also needs a new operator approval. After a fault,
review/release the evidence and explicitly review the exact fault. Review leaves
access disabled and does not reset hardware or prove recovery.

Disabling workspace access prevents new admission. **Close source resources**
is the operator's separate cooperative cleanup action, not confirmed Stop.
Replacing settings revokes access and requests resource closure while preserving
the old attempt's identity. Switching panes does not replace the owner. Drafts and uncertain replies survive
visits to Bench/Tickets. Passive polling discovers captures started through the
shared API; it never starts one or clears uncertainty. While a request is pending,
a source is open or attention is needed, the other views show a return link to
C5 capture. Source closure and confirmed Stop remain separate facts.

## Record while monitoring

Select **Recorded capture**, set the source lifetime and recording budget, then
Start under the same reviewed grant. The UI budget is 1–4096 MiB (default 64 MiB);
the API accepts 4096–4294967296 bytes. Recording starts automatically. Its
create-new `.csr3` file and `.pending` companion live in the host recording
directory. File setup runs before the port opens. Save is disabled for this mode.

The live view keeps the latest 8192 original/classified records. `records` is the
whole-attempt count and `first_record` is the oldest retained offset. An expired
page cursor refuses explicitly; **Latest retained evidence** deliberately starts
from the oldest currently retained record. Earlier data may still be in the
recording; the live window is not the saved file.

Recording status shows submitted/written counts, failure or budget exhaustion,
and finalization separately from source state. Written means the file write was
accepted, not that every row was individually synced. Only **saved** establishes
successful final verification and file sync. Slow storage, a full queue, a budget
limit or a write failure stops this recording's admission permanently; reception
continues. Stop the source deliberately. Release waits for the source and storage
worker to close, preserving the last result. No automatic retry or deletion.

The incremental reader can recover a verified prefix from an incomplete/damaged
file without inventing source Stop. Complete finalization binds the original
ordered records to the source summary. This is accidental-corruption detection,
not cryptographic authentication. Keep the pending companion with incomplete
recordings. Expand **Saved recordings** and Refresh recordings to discover files, including
previous app instances. Candidates are unverified until selected. Opening/pages
run as background queries and show finalized/incomplete/damaged status, verified
record count and the saved source summary. This does not disable live Stop.
Changed files require a fresh list. The catalogue scans at most 4096 entries and
returns at most 128 candidates; truncation is explicit. It rejects symlinks and
checks file identity before/after reading, but is not a security boundary against
another process deliberately changing the filesystem concurrently. Sustained hardware throughput still needs a separate
bench test; the earlier twenty-frame receipt covers finite capture only.

## Attach an AI client to the same capture owner

Build `cansim-automation` as described in the
[virtual client guide](virtual-ai-automation.md). In the C5 workspace, explicitly
share capture access with AI and copy the displayed private client configuration.
It launches the stdio adapter with `--desktop-endpoint` and
`--allow-physical-capture`, and puts the temporary credential in
`CANSIM_DESKTOP_TOKEN`. Keep that configuration private. The server does not
upload evidence; the client may send results to its model provider.

Sharing exposes the owner but never enables the workspace's physical grant.
Both the host bridge scope and client launch opt-in must permit capture actions;
virtual-control permission alone cannot do so. Without the physical opt-in,
an attached client can inspect the exposed capture status and pages only.
Standalone clients and legacy virtual-only bridges have no capture capability.
No tool enables access, changes its target, clears faults, resets or flashes.
An AI can prepare a proposal with `cansim_capture_workspace_inspect`; installation
and physical approval remain explicit operator actions.

| Tool | Arguments and result |
| --- | --- |
| `cansim_capture_status` | `{}` returns current scope, definition, grant, next attempt, retained source/export/fault and limits. |
| `cansim_capture_start` | Exact `scope`, full `target`, decimal-string `attempt` from `next_attempt`, integer `lifetime_ms`; returns a snapshot after admission, not handshake completion. |
| `cansim_capture_start_recorded` | Same identities as Start, `lifetime_ms` within status `limits.recorded_lifetime_ms` (currently at most 30000 for C5) and integer `max_bytes` 4096–4294967296. Host selects the path. Inspect independent `attempt.recording` status. |
| `cansim_capture_page` | Current `scope`, retained `attempt`, `cursor: null` initially or the returned `next` cursor, and `limit` 1–32; original records plus next cursor. |
| `cansim_capture_stop` | Current `scope` and retained `attempt`; requests Stop, never claims confirmation from admission alone. |
| `cansim_capture_export` | Current `scope` and retained `attempt`; starts one host-managed archive job after collection. Inspect status until terminal. |
| `cansim_capture_recordings` | `{}` admits a background catalogue query; candidates remain unverified. |
| `cansim_capture_recording_page` | Listed `recording_id`, zero-based integer `start`, `limit` 1–32; admits a background integrity/prefix read. No path argument. |
| `cansim_capture_recording_job` | `job_id` returns running/complete/failed with result/error. Latest query also appears as `recording_job` in capture status after a lost reply. Last 16 jobs retained; one active query. |
| `cansim_capture_release` | Current `scope` and retained `attempt`; explicitly releases collected evidence after any export or recording job finishes. |

`scope` contains decimal-string `instance`, `revision` and `grant_epoch`.
`target` contains `network`, `provider`, `endpoint`, `channel`,
`nominal_bitrate_bps` and `data_bitrate_bps`. Copy these objects from the current
snapshot, rather than reconstructing or guessing a device. The attempt retains
its original definition/scope separately if settings change. IDs are correlation
fences, not authentication. Unknown/duplicate fields and stale targets refuse.

For example, after an operator has enabled the reviewed workspace, a client
should inspect, copy its `scope`, `definition.target` and `next_attempt` into one
Start with `lifetime_ms: 10000`, inspect until Capturing, then explicitly Stop
before expiry. Inspect until collected, export once, inspect until complete,
and release only after retaining the evidence it needs. A fault or uncertain
reply interrupts this sequence: inspect and report, never automatically retry.
All capture schemas are available in `tools/list`; this sequence is not automatic
permission to execute a physical test.

The authenticated loopback transport retains its existing bounded requests and
4096-request budget. Capture pages use 32 records to bound replies. Start admission
and connection revocation serialize on the same owner lock. Disabling AI access
revokes queued/new AI requests but leaves the workspace grant and already-admitted
source intact; native Stop remains available. Closing a client also does not Stop
or Save. App exit requests resource cleanup; old credentials and process-local
identities cannot authorize the next app instance.

For recorded capture, the corresponding client sequence is status →
`cansim_capture_start_recorded` with copied identities, `lifetime_ms: 60000` and
`max_bytes: 67108864` → status/pages → explicit Stop → status until collected and
recording closed. Check `finished`, `first_failure` and `limit_reached`; do not
infer saved evidence from source Stop. No separate export call is needed.

Current limits: the saved browser covers incremental `.csr3` files only; no
arbitrary file path API, live charts, scenario TX or sustained physical reliability claim.
The [owner contract](../architecture/capture-workspace-owner.md) and
[integration receipt](../plans/capture-workspace-integration.md) record exact
semantics and verification.
