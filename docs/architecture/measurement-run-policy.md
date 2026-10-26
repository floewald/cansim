# Measurement runs, transmit permission and recording

Status: approved product direction from the 2026-10-16 discussion; runtime
migration is pending. This contract does not rename wire operations, remove
current guards, grant hardware access or select a general physical transmitter.

The fixed guarded-v2 Operate UI now implements a scoped
[measurement workspace](../user-guide/measurement-workspace.md): fresh Start
review, capture-only Start and native Stop/join/eligible file completion. It
does not implement the general Active simulation permission/orchestration below;
explicit one-use Arm/target/Disarm remains. Native Stop rejects concurrent staging,
closes further admission, waits up to 2 s for source completion before requesting
resource release, and retains actual Stop/Disarm/storage outcomes. This wait is
not an upper bound on OS I/O join. Pane switching remains passive.

## Vocabulary and user workflow

Use **Start measurement / Stop measurement** for the operator's run lifecycle.
Measurement is familiar instrumentation terminology and is used by CANoe; see
Vector's [measurement/simulation tutorial](https://support.vector.com/sys_attachment.do?sys_id=b1d992aa1bcca094d2cd97de1d4bcb4b).
The Cansim mode labels below are descriptive product wording, not a claim to
copy CANoe's exact labels or configuration behavior.

| Selected mode | What Start means | Physical application traffic |
| --- | --- | --- |
| Virtual | Run the configured virtual setup. | None; no hardware grant. |
| Monitor only | Observe the explicitly selected physical channels. | No application CAN transmission; not necessarily electrical silent/listen-only mode. Controller ACK/error activity is a separate capability/configuration question. |
| Active simulation | Start the explicitly configured physical run, including its approved actions/traffic. | Only within the selected CAN target/configuration, allowlist, limits and policy; not an unrestricted sender. |

Connection, capability discovery, capture readiness, measurement run,
recording and transmit permission remain distinct application states even if
the UI offers one deliberate Start action. Opening a port, loading a project,
reopening a recording or restoring a window never authorizes transmission.

For an active physical run, Start is an explicit arming action: before dispatch
show the selected interface/channel/bitrate, configured outbound behavior and
the applicable audit/bench policy. Refuse missing/contradictory settings or
unsupported capabilities; do not hide permission behind a generic Connect.
An operator should not need to confirm each frame of an approved cyclic run.
Interactive actuator/debug/AI policies may require an additional explicit
**Arm / Disarm** step, without imposing it on all workflows. These are the
user-selected UI labels, with plain-language help explaining permission and
the fact that Disarm does not stop an actuator.

## Application intent is not the wire capture Start

`SessionPayloadV2::Start/Ready` only establishes the capture identity and receive
boundary. It never grants TX. A future application-level active-measurement
Start must explicitly orchestrate the selected protocol-specific permission
under the operator's action. Do not reinterpret existing capture Start packets,
Ready, a saved mode, retries or reconnection as authorization.

The current H2 fixture still uses its explicit **Arm → one target → Disarm**
wire policy, including expiry, one-use and final enqueue guards. Keep those
technical names in codecs, diagnostics and the learning/bench procedure until
a separately reviewed implementation changes them. The one-use fixture is not
the future normal rest-bus workflow. A label change cannot make a one-use grant
reusable or automatically renew it. Expiry/reconnect/fault never auto-rearms.

Stop measurement closes admission of new run work and requests the selected
protocol's revoke/drain/stop sequence. Pending, confirmed and uncertain outcomes
stay visible. It does not undo controller-admitted work or prove that ECU/
actuator outputs stopped. Independent actuator power-off remains necessary.
Stopping a trace recording is a different operation and does not stop the run.

## Optional traces versus required command audit

### One recording workflow

Approved clarification2026-10-20: provide one user-facing traffic-recording
workflow for the selected measurement/source, whether the user is observing or
also has explicitly authorized control. Do not add separate "receive-only
recording" and "control recording" UI modes to mirror temporary implementation
boundaries. Measurement mode and transmit permission remain independent; this
does not collapse Virtual/Monitor only/Active simulation or authorize TX.

Recording-size limits and stop/linked-trace behavior belong in Settings and bind
at recording start. The current growing RX implementation is an internal
checkpoint, not a new product mode or proof that native guarded recording is
already long-running. Integrate the supported path behind the existing recording
workflow; report actual capabilities/limits rather than silently switching paths.
The [guarded application composition](../plans/guarded-growing-recording.md)
now supports growing optional traces alongside bounded required audit, with the
same attachment API. [Native Settings integration](../plans/native-growing-recording.md)
now binds size policy behind existing guarded traffic recording, without another
recording mode. Native-window/HIL/load acceptance remains separate.
The native monitor also drains settled raw batches when traffic recording is
unchecked, retaining only bounded display history and the actual terminal
source summary. Eviction is not CAN loss or a saved trace; optional recording
is needed to reopen older raw observations. This changes neither required
command audit nor transmit permission. Legacy finite CLI APIs remain separate.

All outbound actions retain distinguishable intent/dispatch/result audit facts.
A downloadable full traffic trace is not the same thing as the command audit.
Whether durable command audit is mandatory is a Start-bound project/bench
policy, not inferred from whether the operator pressed Record. Persisted audit
schema/acknowledgement barriers must be specified before a live binding.

| Evidence condition | Required behavior |
| --- | --- |
| Optional trace writer fails or operator stops it | Report recording failure/verified prefix without automatically stopping simulation, revoking TX or inventing CAN loss. Independent source/authority faults still apply. |
| Required command audit cannot start | Refuse active control readiness before dispatch. Receive/diagnostics may remain available and must not be labelled active control. |
| Required command audit fails during the fixed guarded demo | Latch new control-enable/Arm and target requests off; preserve bounded receive/diagnostics and protocol-valid explicit disable/Disarm. No automatic retry, detach/downgrade or later healthy-tail recovery. |
| A command was already controller-admitted | Preserve its actual terminal/Unknown evidence. Audit failure does not cancel it, prove a stop or erase its correlation. |

The guarded motor demonstration selects **required command audit** when its
recorded-control composition is implemented. This is separate from its optional
full trace recording; stopping the trace cannot detach required audit. A future
less restrictive profile still records outbound audit facts and must state its
retention/failure guarantees; do not silently add an unaudited control mode.

Already-running physical cyclic/rest-bus output on mandatory audit failure needs
its own selected profile disposition before that feature is implemented.
Blocking new explicit commands does not answer whether existing periodic output
continues or stops, and neither choice is universally safe for every ECU.
The fixed demo has no cyclic sender; do not invent one to settle this later gate.

## Verification and migration

Use real provider → application consumer composition at the affected boundary:

- Virtual/monitor Start and Connect/discovery cannot produce an Arm/TX request.
- Active Start requires deliberate selected scope and compatible capabilities;
  a wire Ready alone cannot satisfy it. Stale scope/queued intent is refused.
- Optional trace failure leaves otherwise-valid run permission unchanged;
  required audit failure inhibits new targets. Source faults still latch under
  either policy. Required-audit unavailability refuses before a control write.
- Trace Stop leaves required audit attached; slow writers never hold source/
  presentation locks. Record Stop, measurement Stop and resource close each
  retain their own receipt and uncertainty.
- Existing one-use/expiry/correlation and no-automatic-retry regressions remain
  intact. A Disarm/Stop receipt never becomes motor-stop proof.

These are future acceptance rules, not implemented test or HIL results. Preserve
the [session-v2 contract](gateway-session-v2.md),
[physical safety rules](../safety/physical-bus-and-automation.md) and protocol
family boundaries. No universal frame/send/permission API or UI redesign is
introduced by this planning update.
