# Workflows and rules

This page is the practical map of Cansim's engineering rules. It links to the
authoritative detail instead of replacing it. Use it to choose the right amount
of process and to expose what a result does **not** yet prove. For agents, the
[repository skills](../README.md#recurring-agent-workflows) select the same
workflows without duplicating their rules.

## The common loop

For every slice, state the outcome, a near miss, the smallest useful evidence,
and the still-unproven adjacent claim. Then use this loop:

```text
Decide scope → synchronize main and branch → implement/document
→ verified checkpoints/review → final relevant gate → PR and merge approval
→ GitHub merge → synchronize main → next slice
```

The [engineering harness](harness.md) defines the detailed branch, test,
review, and quality-gate rules. A passing build is evidence for only the claim
that the build exercises; it is never automatic proof of a UI, timing,
recording, or physical-bus claim.

The [Git workflow](git-workflow.md) defines one bounded outcome per branch/PR,
when to integrate, exact-head evidence and approval, cleanup and deferred draft
versioning. Checkpoint commits are allowed; unrelated work must not accumulate
on a branch whose integration is pending.

## Which workflow to use

| Work | Default workflow | Minimum evidence | Important non-claim |
| --- | --- | --- | --- |
| Unexpected behavior or HIL incident | [Diagnostic analysis](diagnostic-analysis.md), then the relevant delivery lane | Preserved evidence, falsifiable hypothesis, deterministic reproducer and near miss | A synthetic scenario or a mitigation does not prove the historical root cause. |
| Documentation or a small isolated UI improvement | Fast lane | 3–5 observable checks and the relevant local gate | Does not prove native desktop behavior beyond the checked path. |
| Domain semantics, timing, transport, recording, decoding, simulation, or hardware transmission | Deep lane | Acceptance plan/evidence matrix, low-level test first, final gate, one targeted adversarial review | Does not prove representative load or another adapter/platform. |
| Virtual fixture or simulation behavior | Deterministic virtual workflow | Fixed inputs/virtual time; stable events, order, values, and timestamps | Does not model wire arbitration, electrical faults, or real-time behavior unless explicitly implemented. |
| Imported DBC/ARXML/Vector material | Interchange workflow | Approved safe fixture plus exact import/retention/error behavior | Does not prove arbitrary Vector project compatibility or expose proprietary artifacts. |
| Physical HIL bench | Opt-in HIL workflow | Wiring/run record, explicit arm, observed result, declared limits | Does not prove the Cansim adapter, CAN FD, timestamp accuracy, load, or vehicle readiness. |
| UI automation or AI tool | Capability-and-audit workflow | Typed action contract, virtual default, safety-state/near-miss tests, audit evidence | Does not authorize or silently arm hardware transmission. |

## Rules that prevent common blind spots

### Evidence and claims

- Keep raw protocol facts, decoded signals, derived UI rows, and audit events
  distinct. A chart is a projection, not the source of truth.
- Test the closest meaningful near miss: wrong CAN identifier form, DLC,
  payload, role, order, arming state, or imported definition.
- Record *still unproven* facts next to positive results. For example,
  three HIL pings prove the small bench path, not high-rate capture.
- Make virtual scenarios deterministic. Wall-clock waiting is observation, not
  proof of simulator behavior.
- For recurring transport failures, check
  [bounded diagnostic evidence readiness](diagnostic-analysis.md#transport-evidence-readiness)
  before the next investigation; distinguish diagnostics repaired, fault handling
  verified and root cause resolved in its result.

### Ownership and external state

- A serial port, physical adapter, recorded artifact, and vehicle/bus target
  each have one named operator or process owner at a time.
- Never terminate a process merely because it owns a serial port. First show
  its identity and ask its operator to close it; an interactive monitor may be
  deliberately running a manually armed test.
- Treat USB-port names as connection handles, not durable board identities.
  Re-identify the board after reconnecting and record the role chosen for that
  attempt.
- Never assume a local file, board configuration, build output, imported
  artifact, or external device still reflects an earlier conversation. Inspect
  the state that the next action depends on.

### Physical and automation safety

- Virtual is the default. Physical transmit requires an explicit adapter,
  target, bitrate, arm action, and audit trail.
- Keep physical commands narrow: no generic raw-frame console, no automatic
  transmission on boot, and no automatic retry after a controller fault.
- Stop and preserve evidence on an unexpected controller, wiring, loss, or
  safety-state fault. Do not “try random changes” while powered.
- Automation must use the same application safety/audit boundary as the UI;
  screen clicking is not a substitute for a typed capability.

### Architecture and integration

- Preserve `UI → application → domain → adapters`. Adapters translate external
  protocols; they do not own signal meaning, panels, workspace policy, or
  simulation truth.
- Keep protocol families typed: CAN and future LIN share session/recording
  coordination but do not collapse into a misleading universal frame/send API.
- Keep Cansim-owned workspace configuration separate from imported Vector
  material. Make supported interchange explicit and reject/retain unsupported
  material honestly.
- Grow by tracer bullets. Measure before committing to a throughput, storage,
  driver, or desktop-rendering architecture.

## HIL-specific preflight and incident rules

Select the actual profile through the [HIL guide](../../hil/README.md), then
use its procedure and local run record. The H0 wiring tracer is not the H2
protocol. A receive-only check does not require a new flash; build/flash, intake
and physical control need distinct authorization and evidence.

1. With power removed, verify identity, wiring, shared ground, and termination.
2. Flash and verify each role separately; write down the observed serial ports
   for this attempt.
3. Open only the monitor needed for the action. If it reports a lock, identify
   the owner; do not kill it automatically.
4. Verify the idle/ready message before the operator issues the documented
   explicit start command.
5. Capture PASS/failure output, classify warnings, and record the scope limits.
6. If a full boot banner repeats while untouched, USB disconnects, a brownout,
   controller fault, bus-off, or unexpected transmit occurs: stop, power down
   if needed, preserve the log, and diagnose before retrying.

An initial repeated/partial ROM banner immediately when a serial monitor opens
can result from its RTS/DTR reset behavior or attaching mid-boot. It is not by
itself a CAN failure. Repeated resets after startup are an investigation item.

## Rules to introduce when the product reaches them

These are deliberate future checkpoints, not premature framework work:

| When we add… | Add this rule/checkpoint |
| --- | --- |
| A hardware gateway | Adapter capability report; stable device identity; receive/loss/timestamp provenance; arm lease and outbound audit contract. |
| Recording/replay | Versioned format, integrity/recovery behavior, bounded queries, retention policy, and a clear difference between history inspection and replay. |
| DBC/ARXML | Golden safe fixtures, schema/version provenance, unsupported-feature reporting, and no confidential source data in Git. |
| High-rate traces | Measured load profile, bounded UI batching/backpressure, explicit overflow facts, and performance budget—never silent drops. |
| Panels/scripts/AI | Declarative panels where possible; permissioned versioned APIs; capability scopes; virtual-first defaults; reproducible run/audit records. |
| CAN FD/LIN/diagnostics | Per-protocol contract and physical capability checks; no assumption that Classic CAN evidence transfers to another protocol. |

## Current evidence status

Use the [current-work handoff](../plans/current-work.md) and its linked run
records for the latest checkpoint. Keep this page as a workflow map, not a
second growing evidence history. Each HIL record states its own non-claims;
the virtual engine remains the normal development and test target.
