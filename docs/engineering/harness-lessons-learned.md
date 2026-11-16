# Harness lessons learned

## 2026-11: Keep pending operations visible across workspace navigation

A source may already be opening while its Start reply is pending. Project that
pending state into the persistent navigation status before a receipt exists,
and retain uncertainty after a lost reply. Test with a deferred actual component
command while navigating away and back. Attribute errors and recovery controls
to their owner: an unrelated motor-project error must not appear as a C5 fault.

## 2026-11: Guard late project replies across measurement transitions

A desktop Open can be pending while an attached virtual client starts and
stops a measurement. Checking only the latest running flag on completion
would accept that old reply. The project store records the observed run
epoch and checks it before replacing a draft or rebinding a saved version.
The regression delays Open through both transitions and verifies that the
original draft, saved ID and baseline survive. For Save, a completed disk
write and applying its reply to the current editor are separate outcomes.
## 2026-11: Durable admission and supervision need real failure boundaries

The active C5 bench review found that an unbuffered audit write can be short
without raising. Write the entire authorization and verify sync before enabling
either peer; preserve original, cleanup and later transcript-write failures
without reporting success early. Inject partial/zero writes and sync failures.
A second finding showed that a priority-4 controller worker could starve its
priority-1 UART supervisor during an SDK spin. Verify actual task priorities,
not just the existence of separate tasks. A higher-priority supervisor still
cannot preempt an IRQ-disabled SDK wait or prove physical quiescence; watchdog
and startup-timeout claims remain separate from application expiry.


## 2026-11: Count driver error events and verify source shutdown

The C5 TWAI monitor review found that the v5.5.5 driver can deliver an
error callback with a zero flag mask. Count callback events independently
of their flags. If the driver partially starts and disable fails, preserve
the node and its callback storage until shutdown is confirmed. A console-free
image needs retained phase/error state to distinguish a setup failure from
a clean capture with zero samples. Check these cases with a fake driver
before attributing any result to the wire.

## 2026-10: First-fault preservation must not keep an uncertain writer open

The Rust guarded gateway review found that preserving an initial Source fault
also preserved an enabled diagnostic lane after a later SDK write error. That
could retry the same uncertain Failed report. The SDK-error regression failed
before `write_failed` permanently closed the lane; the existing short-count
test alone did not cover this path. Preserve the first reason and the retained
packet, but separately latch every output lane closed on uncertain writes.
Repeated source notifications must not re-enable it. This software finding is
not a demonstrated cause of the historical watchdog/silence incident.

## 2026-10: Compare clock monotonicity at every sample, not only emitted edges

The experimental Rust GPIO26 witness checked time against its last emitted
edge, missing a regression between edges (`0→90000→80000→100000us`). Its
targeted review found that it could emit an apparently valid edge afterward.
The red-first `witness_latches_backwards_time_even_between_edges` regression
now requires permanent disable. Separate last-sample and last-edge timestamps
preserve both monotonicity checking and the100ms emission gate.
Reusable rule: an output cadence is not the clock-observation horizon; test
backwards steps within a period as well as across output boundaries. Safe Rust
does not eliminate these timing-logic defects. No historical gateway cause or
physical timing claim follows from this software repair.

## 2026-10: Validate saved editor bytes and bound local file opens

A VS Code companion review found that a clean editor buffer can differ from
the file a subprocess reads. Compare bounded saved bytes with the buffer before
and after a deliberate validation and suppress stale requests; state that the
separate path read cannot rule out an A→B→A race. Open only regular files with
platform-appropriate nonblocking/no-follow safeguards, and regression-test a
FIFO so validation cannot hang before its child-process timeout.

## 2026-10: Cancel delayed navigation when the user selects newer evidence

A passive signal watch can verify a source asynchronously before selecting its
raw frame. Review found that an older verification could still overwrite a
newer watch, chart, raw-row or ARXML selection. Guard both the exact owner and
selection identity and a synchronous navigation generation; invalidate it on
all competing selection paths. Test deferred replies in the real workspace and
keep active trace filters visible rather than silently changing them.

## 2026-10: Bind project actions and results to complete identity

A project editor review found that a queued old handler can capture stale
values after a synchronous edit, and that participant identity alone is not
unique across ports on different networks. Bind actions to synchronous draft
and destination versions before admission; preserve the attempted path for
partial-write errors. Match results using the validated network and participant,
and exercise the actual producer with one participant on two networks.

## 2026-10: Negotiate compact private replies with older clients

An independent review found that adding a capability to strict handshake
metadata breaks older clients, and larger additive projections can exceed
their existing reply limit. Preserve the old handshake and wire variants;
probe optional capabilities separately, test both version directions, and
return an explicit bounded error when a legacy reply cannot fit. Also freeze
the working tree before a validation receipt: concurrent edits invalidate the
receipt even when its individual checks pass.

## 2026-10: Parallel test roots need more than a wall-clock timestamp

Two parallel recording tests failed with symptoms consistent with sharing one
temporary directory. A process ID plus system-clock nanoseconds can collide
when parallel callers observe the same clock tick. Add a process-local atomic
counter to the test-root name and prove uniqueness with a fixed-clock
regression. Preserve failed-test artifacts and the original failed gate; a
passing follow-up verifies the test isolation fix, not the unlogged exact root
chosen by each prior failing test.

## 2026-10: Read-only background jobs still have owner and retry semantics

A recording-discovery review found that an empty workspace becoming populated
could discard the pending job reply, or let a foreign owner's completed result
survive a later owner change. Track the source owner from admission through
completion, preserve the same-owner transition, reject delayed foreign replies
and clear foreign completed state. Test all three interleavings. A read-only
job can also allocate handles or invalidate selections: MCP `readOnlyHint` is
not evidence of `idempotentHint`. Advertise stateful job admissions as
non-idempotent and test the real tool catalogue rather than recommending retry.

## 2026-10: A detached view must not mount an execution-owning entry point

Sharing the intended session backend is insufficient if the new window mounts
the whole application: an unrelated startup effect may create/run a fixture.
Use an explicit passive entry and test open/reload through its real bootstrap,
not just the child component. Keep window permissions source/label scoped and
reject delayed replies after view/source invalidation. This is view-lifetime
evidence, not a new engine or a same-account security sandbox.

## 2026-10: Freeze admission receipts before launching background work

A worker can update an atomic progress counter before its admitting call
returns. Re-reading that counter while projecting an otherwise pre-operation
snapshot makes the accepted receipt scheduling-dependent. Capture the pending
job and recording metadata before launch; expose live counters only through
later inspection. Keep a deterministic near-miss test that changes live
progress before projecting admission. A real native producer fixture should
retain those counters, clocks and raw bytes rather than normalizing away the
race. Synchronous spawn failure must still return its actual terminal failure.

## 2026-10: Recording admission is not a whole-fixture transaction

Managed transmission admission protects one transport operation, not previously
dispatched scheduler time, plant changes or earlier emissions. Stage a recorded
session through its initial durable drain before installing Running; test a
failure after `RecordingStarted`, not only directory creation. Later emission/
write failure must retain admitted evidence and latch clean-Save refusal. Test
the actual partial prefix and clock, not assumed rollback. Measure the real
writer inside the intended request budget before wiring UI/API controls; a
successful tiny trace does not prove a maximum-rate step fits a client deadline.

## 2026-10: Verify a protocol revision with its actual consumer schema

The modern MCP path passed direct discovery/tool tests but the official current
SDK refused its first tool list: the new cacheable-result fields were missing.
Discovery has the same requirement even though the probe accepted its minimal
shape. Add required-field regressions against the authoritative schema and run
the real client through discovery, list and tool execution—not only connection.
Use zero-TTL/private catalogues so an access grant never leaks through a shared
cache. This is wire compatibility, not additional application permission or
every vendor host's UI acceptance.

## 2026-10: Preserve raw JSON through the actual transport envelope

The shared-desktop bridge's first real Tool request failed before dispatch:
Serde's internally tagged enum buffers its variant and cannot deserialize
`serde_json::RawValue` directly. An externally tagged private envelope preserves
the direct parser and duplicate-field rejection. Keep an actual socket and
stdio-to-owner composition test; compiling structs or passing only Hello does
not establish Tool compatibility. The independent SDK reproduced the failure
and passed after rebuilding the fixed host and adapter. This changes no physical
authority or client trust boundary.

## 2026-10: A search-path miss is not an acquisition failure

A one-shot analyser check refused its gateway opening because the original
supervisor treated every `failed` substring as a source fault. The FX2 firmware
was absent in the first search directory but successfully loaded from the next.
Recognize only that exact startup sequence, require the matching successful
open/upload and ordinary transfer receipts, and retain the original messages.
Test unresolved/wrong-file fallback and genuine acquisition errors alongside
the valid case. A parser repair must preserve deadline, ownership and no-retry
guards in the actual supervisor, not only its isolated parser test. Offline
replay is not a rerun of hardware or closure of a watchdog incident. See the
[bounded receipt](../../hil/fixtures/workspace-analyser-check-2026-10-25.md#offline-readiness-repair).

The final-verifier review also found that a hash-pinned saved Python analyser
relied on metadata assertions: an inherited `PYTHONOPTIMIZE` could disable them
while leaving hardcoded output labels unchanged. Source identity alone does not
preserve execution semantics. Force the intended child interpreter settings and
test the actual child under an optimized parent; keep acceptance guards enabled
independently of Python's `assert` mode.

## 2026-10: Audit retirement is an asynchronous lifecycle phase

The growing command-audit review found two boundary risks: admitting Arm near
capacity without reserving a complete cycle, and linking late old evidence after
an already queued retirement boundary. Reserve worst-case outcome/boundary bytes
before new control. At boundary submission enter an explicit retiring state;
keep intake alive but retain late old TX evidence unlinked and faulted, and
compact/re-arm only after the exact boundary ACK. Test both a blocked boundary
with late input and clean near-capacity refusal, not only sequential cycles.

The forty-cycle native test also caught passive audit byte accounting changing
selection revision before Disarm staging. Keep accounting out of the authority
comparison while retaining actual can-Arm/target/Disarm eligibility and faults.
A lower-layer semantic regression protects that distinction. These are software
ordering/memory checks, not long-duration hardware-reliability evidence. See
[WT3b2](../plans/python-defined-motor-workspace.md#wt3b2--growing-required-audit-and-bounded-live-command-history).

## 2026-10: Recover ownership after an uncertain token-changing action

The virtual workspace review found that lost New-run/reload replies strand a
UI that can refresh only its old token. Keep stale-token mutation refusal, but
offer explicit passive current-owner recovery, including after webview reload.
Test successful native replacement plus lost response, then recover and act on
the new token. Recovery must neither start nor replace a run. The later shared
desktop/MCP slice permits passive current-owner following on mount, but never
uses it to acknowledge a lost-mutation uncertainty latch. The same boundary
check found serde internally tagged unit variants
ignore extra keys despite `deny_unknown_fields`; empty struct variants preserve
the strict no-extra-input contract. Exercise actual JSON, not only Rust enums.

## 2026-10: Place async test barriers at publication boundaries

The growing-RX blocked-writer test could overflow its capacity1 queue before
append began, disconnecting a test signal instead of exercising a blocked sink.
Waiting for append inside the first read was also wrong: Discover write and
read occur within one poll, and publication follows that whole operation.
An idle first read publishes exactly the settled Discover write; the second
read waits for sink entry before allowing overflow. Test the producer's actual
operation/publication order, not a presumed thread schedule or longer timeout.
See the [guarded growth receipt](../plans/guarded-growing-recording.md).

## 2026-10: Freshness and provenance do not prove lifecycle compatibility

The growing-RX review found that a fresh recorder with matching source labels
could enter the guarded finite owner even though its finish protocol was
unsupported. The red-first attachment test now requires early mode refusal and
source closure without a command. When extending a sink, test an actual sibling
consumer's closest unsupported mode, not only the new producer/consumer pair.

## 2026-10: A reader must enforce the writer's policy, not only its checksums

The segmented-prefix review found that a correctly chained extra segment could
be imported under a stop-at-limit policy that forbade linked continuation.
Red-first reader checks also exposed missing header-budget and closure-reserve
validation. Enforce the same persisted policy on both sides of storage, including
structural bytes and the closest CRC-valid but policy-invalid artifact. Keep
inventory damage separate from the local scan boundary so a late gap preserves
earlier valid segments without reconnecting later history. These are software
format invariants, not cryptographic integrity or universal crash guarantees.

## 2026-10: A control/source fault must not silently define diagnostic policy

The guarded gateway's source-failure tests correctly asserted revoked permission,
retained controller uncertainty and no ordinary output. Healthy discovery tests
also passed. Neither requested diagnostics **after** a source fault, so they
never tested whether fail-closed control also made the device uninspectable.
The paired HIL capture narrowed silence to the gateway UART path; it did not
observe the gateway's internal fault reason. A synthetic source-fault regression
then demonstrated this code mechanism, not the original physical trigger.

The [repair](../plans/failed-discovery-regression.md) separates one bounded
read-only Failed report from frozen evidence/control. Partial-write faults still
close output, repeated failure cannot reopen it, and actual C report bytes through
the real Rust adapter/owner must yield explicit failure, not Start/readiness.
A small original host trace independently protects the silent-peer deadline.
Do not replace original evidence with the injected scenario or call software
verification historical root-cause closure. Add this check to the existing
boundary review; no new suite tier, framework or mandatory review round is needed.

## 2026-10: Process-local test names are not globally unique

Five stream tests failed before reaching storage because leftover temporary
directories collided with PID/counter names. A deterministic occupied-name
regression reproduces the shared helper failure. Test setup now atomically
claims a fresh directory with bounded collision handling; existing bytes stay
untouched and other filesystem errors still fail. Do not erase old evidence or
weaken production create-new guards to make a test pass. See the
[repair receipt](../plans/native-guarded-v2-chart.md#gate-blocking-repair-checkpoint--2026-10-17).

## 2026-10: Failure prefixes are not complete source receipts

Native setup review found that retaining original records alone discarded the
available closed receipt's terminal state, Stop confirmation and exact omission
counts. Keep the whole receipt when the owner returns it; distinguish that from
a handshake-prefix backup at consuming attachment/spawn APIs that return only
an error. A failed-handshake regression fails when receipt retention is removed.
Status and finalization must not manufacture the missing terminal diagnostics.

## 2026-10: Success and failure may coexist in one async snapshot

The headless guarded-cycle review found that a ready predicate could hide a
simultaneous required-audit fault, allowing the CLI to sequence another action.
A red-first simultaneous-success/audit-failure regression now checks faults
before accepting readiness; action staging checks a fresh snapshot too. Expected
healthy closure after capture Stop remains distinct from an unexpected close.
Test both facts in one snapshot, not only a later fault-only state. Already
queued/in-progress operations remain governed by the owner; this is no preemption
or new actuator-stop guarantee.

## 2026-10: Closure callbacks and finalized-empty sinks are lifecycle states

The optional guarded-trace review found three near misses: a clock panic could
retain the source inside a returned closed owner; a finalized empty sink looked
fresh by count alone; and failed thread creation could retain an outer lease
while a storage destructor waited. Take source ownership before fallible closure
callbacks, validate sink lifecycle as well as counters, and keep startup cleanup
and reservations in the closure's owned guard. Clock/finalized-sink regressions
failed before repair; an injected spawn failure checks port and lease release
while optional storage remains blocked. These checks do not prove hung OS-call,
process-abort or physical actuator behavior.

## 2026-10: Queue byte limits must bound retained allocations

The finite-v2 recorder review found that a short byte vector could have large
spare capacity. Queuing its Arc preserved that allocation despite a valid length
check; finish receipts could retain the same excess during a blocked join.
A red-first short-content/excess-capacity regression now checks release of the
original Arc. Handoff clones bounded contents (including nested packet payloads),
and finish rebuilds its receipt then drops the original before joining. Check
owned allocation lifetime, not only content lengths, at bounded queue boundaries.
This establishes bounded software handoff, not representative-load performance.

## 2026-10: Async observation failure is not connection release

The physical monitor's deferred component test caught duplicate Connect calls
before the first promise settled. A synchronous pending guard now protects the
native boundary, while generation guards refuse late poll success/failure after
connection replacement. Keep the explicit Disconnect action available after a
poll error: stopping UI polling does not release the native lease. Test with
deferred responses and no hardware; serial runtime remains separate evidence.
The guarded-v2 review extends this to a failed status query followed by a healthy
one: display recovery alone must not restore Arm/target in the same attempt.
Latch the control refusal separately from current query availability, while
keeping deliberate policy-valid Disarm and resource close reachable.

This is a compact, non-confidential log of reusable engineering lessons. It
does not replace a slice's plan, evidence matrix, or final handoff. Add an
entry only when an observed failure or review finding changes a general check;
do not turn every implementation detail into process.

The harness can increasingly automate checks for known invariants. It cannot
autonomously decide product scope, accept a safety model, or authorize physical
bus transmission; those remain explicit human decisions.

## 2026-10: Preset checks need the external application's actual identities

The first PulseView preset and its static check both assumed numeric channel
names, so the check passed while real restoration failed. The fx2lafw driver
actually creates `D0`..`D7`; PulseView matches those internal names before
resolving decoder inputs by display name. Correcting both against the driver
source adds a negative case for the shipped numeric-key mistake. For external
configuration, anchor identities/schema to the owning application or an actual
export, not just agreement between our generator and validator. Static validity
is still not native restore evidence. Save user data before changing device and
avoid repeated additive restores. See the [preset guide](../../hil/config/pulseview/README.md).

## 2026-10: Diagnostic repairs do not resolve intermittent startup causes

The first background-duplex HIL check received real motor status and heartbeat,
but again latched a startup framing fault. Earlier repairs improved rejection
classification and valid-tail retention; neither established the startup cause.
The terminal log still omitted rejected ingress bytes/read boundaries and
capability-write outcomes, so the new run could not distinguish the hypotheses.

Before repeating a recurring transport investigation, prepare bounded evidence
at the rejecting boundary. Report diagnostics repaired, fault handling verified
and root cause resolved separately; update the handoff immediately on failure.
Test host attachment to an ongoing encoded stream, not only clean construction
or a device reboot. A synthetic reproduction remains synthetic until original
evidence supports the same mechanism. See the
[evidence-readiness rule](diagnostic-analysis.md#transport-evidence-readiness).
No extra blanket reviews, new simulation framework or weaker fault latch follows.

## 2026-10: A consumed input batch must not disappear at its first error

The H2 reader's early error return discarded valid prefix and tail evidence
already consumed from USB. A red-first synthetic capability → broken envelope
→ frame scenario distinguished this from electrical loss by comparing combined
and split reads. Native intake had a second early-return boundary, reproduced
separately with a rejected application fact followed by a valid one.

Return ordered item results and finish bounded admission before reporting the
first error. Evidence continuation must not restore command eligibility: test
pending control replies, post-fault TX refusal and internal error cleanup that
could accidentally clear a latch. This is a software regression, not a claim
about the cause of an old HIL incident or durable error export. See the
[repair evidence](../plans/h2-read-batch-evidence.md).

## 2026-10: A fault latch must inspect adverse values, not only event variants

The incremental H2 review found that handling loss/protocol/disconnect variants
alone missed `Health(Faulted)`, controller bus-off and a gateway unknown terminal
outcome. Cache eviction and later valid status could then hide a reason to
block new control. A red-first cache-one regression now covers those values,
including the correlated terminal path, historical status and explicit Disarm.

For incremental diagnostics, enumerate adverse values inside otherwise normal
event variants, plus the healthy near miss. Successful tail input must not
clear the first fault or make current status valid again. This software check
does not establish actual bus-off, lost acknowledgement or actuator-stop behavior.

## 2026-10: Batch-end equality cannot validate queued authority

The duplex-owner review reproduced a queued Arm escaping after capability
changed from 500 to 250 kbit/s and back inside one consumed batch. Comparing
only the final snapshot hid that transition. A red-first gated regression now
checks per-item authority changes: any transition advances a checked revision
before dispatch, even if the final capability matches the original. Normal
status updates do not invalidate intent; valid tail evidence is still retained.

When batching authority updates, retain transitions rather than only net
differences. Use a constant-size authority key, not cloned display history per
item. This scheduling check establishes neither actual serial deadlines nor
physical acknowledgement or actuator safety.

## 2026-10: A local Disarmed enum can survive an uncertain Arm write

The terminal HIL review found that partial Arm or flush failure can leave the
application lifecycle Disarmed while the device may have received the command.
Checking that enum alone admitted quit and understated deadline uncertainty.
A red-first regression now requires no pending dispatch or latched fault as
well as Disarmed; quit and resource-shutdown warnings share that predicate.

When interpreting resource-close guards, combine lifecycle with uncertainty
evidence. A retained enum is not proof of device authority, and even confirmed
gateway Disarm is not actuator-stop proof. The small bench conservatively
blocks quit on every latched fault; it does not automatically clear or retry it.

## 2026-10: Small commits need a bounded integration loop

PR #1 eventually integrated 129 commits beyond GitHub `main`; local `main` was
also ahead of its remote while behind the active branch. All existing branch
tips were ancestors, so this was integration drift, not proved lost work or a
merge conflict. Small checkpoint commits had accumulated across unrelated
outcomes without closing the delivery loop.

The [Git workflow](git-workflow.md) now requires one outcome per branch/PR,
explicit merge readiness/approval and synchronization before the next unrelated
slice. Use the first-parent log for a compact integration history; do not erase
reviewed commits for cosmetic reasons. These are procedural checks, not an
automated Git guard or permission to merge future PRs.

## 2026-10: Storage obstruction does not prove definite rejection

The finite recording plan review found that obstructing a chunk/manifest path
exercises the writer's conservative indeterminate-I/O result, not its definite
pre-write rejection. Added a real fact-limit regression alongside those fault
tests. It checks unchanged sink acknowledgement, a separately admitted pending
fact, the typed rejection and stable first failure after refused cleanup calls.

When testing persistence health, prove rejection and uncertainty separately at
the boundary that knows the difference. Neither means success; uncertainty
must never authorize replay. These local-file tests do not establish disk-full,
power-loss, high-rate or hardware behavior.

## 2026-10: A build-profile label must match compiled behavior

The fault-bench review found that a saved SDK configuration could enable fault
behavior in a normal physical build while the manifest still labelled it
`physical`, or disable injection in a build labelled `fault-bench`. Supplying
SDK defaults is not proof of the final generated configuration.

The actual component now receives an expected-profile compile definition and
rejects both mismatch directions against the generated SDK flags. Synthetic
configuration regressions prove these guards alongside H2/servo exclusions.
Manifest hashes/labels remain necessary but cannot substitute for checking the
behavior they identify. Apply this rule to future debug/test/actuator profiles;
SDK compilation and real image acceptance still need their own evidence.

## 2026-10: A rejected packet is not necessarily corrupt data

**Context.** A passive capture retained eight `CorruptPacket` concerns before
capability. Code inspection showed the same label for decoder failures and
payload-valid traffic rejected by startup/scope/sequence guards.

**Correction.** A red-first encoded startup scenario demonstrates the ambiguity;
host rejection reasons now distinguish the layers without admitting early
traffic or advancing the accepted horizon. Snapshot and stream regressions
also exposed the storage encoder's constant reason tag: diagnostics are useful
only if their specificity survives recording/reopen. Historical coarse facts
remain unchanged, because their rejected bytes were not captured.

**Reusable rule.** Preserve the reason at the boundary that knows it. Test
classification, state non-mutation and persistence together. A diagnostic
repair is not proof that an old hardware incident had that cause; retain a
small fault tree and a next discriminating experiment rather than inventing it.

## 2026-09: Physical command admission needs semantic validation

**Context.** The initial `BenchLeaseV1` policy for the H1 motor bench checked
the CAN identifier, identifier form, frame form, and DLC of a transmit request.
That was insufficient for a command whose payload has a range, flags, and
reserved bits.

**Failure mode.** A Classic-CAN `0x100` frame with the correct DLC but an
invalid target (`1001`, outside the fixture's `0..=1000` range) could be
admitted. It could also consume rate-limit capacity before a later layer
rejected it.

**Correction.** The narrow frame rule now calls the owned
`motor-target-v1` decoder to validate payload semantics before admission. The
regression test
`invalid_semantic_payload_is_rejected_without_consuming_rate_capacity` proves
both rejection and that a later valid command still has the same capacity.

**Reusable rule.** For a transmit-capable policy, test identity/form/DLC and
the closest malformed semantic payload. A rejected request must not mutate
admission state, consume authority, or enter a transmit queue.

**Limits of this evidence.** This host-only test does not prove USB packet
handling, firmware queue clearing, controller transmission, physical CAN
receipt, or motor behavior. Those require later boundary and opt-in HIL
evidence.

Related decision record: [H1 `BenchLeaseV1` policy](../plans/h1-bench-lease-policy.md).

## 2026-10: A physical-flash manifest must cover the complete image set

**Context.** The guarded H1 flash helper initially bound its physical-build
manifest to the application binary and the generated `flash_args` file.

**Failure mode.** `esptool write_flash @flash_args` also writes the bootloader
and partition table. Replacing either referenced image after the build left
the application and argument-file hashes unchanged, so the helper could claim
to flash a verified build while writing unverified bytes.

**Correction.** The helper now parses only its supported, ordinary image-entry
layout, hashes each referenced image together with its offset and relative
path, and verifies the whole set before it can invoke the flashing boundary.
The host-only contract mutates the bootloader and partition-table images in
turn and proves that both cases stop before the stubbed `esptool` call.

**Reusable rule.** A manifest that authorizes a physical action must bind every
input consumed by that action, not merely the most visible application artifact.
Reject an unknown input layout rather than silently treating unverified inputs
as covered.

**Limits of this evidence.** This proves a local pre-flash integrity guard. It
does not prove board identity, electrical isolation, successful programming,
or CAN behavior; those remain explicit operator and HIL checks.

## 2026-10: Make deep-lane work resumable before it becomes broad

**Context.** H1.2b combined shared-contract movement, event serialization,
filesystem durability, recovery, and application analysis in one agent task.
The task reached partial implementation but exhausted its working budget before
producing a compilable, reviewed checkpoint.

**Correction.** Split such work into independently compilable checkpoints.
Each checkpoint uses its focused test and diff check; the full workspace gate
and completed-diff review occur once at the actual feature boundary. Preserve
the branch/worktree and record the exact next focused command so a resumed run
audits existing work rather than reconstructing it.

**Reusable rule.** Small slices are only efficient when they also have cheap,
specific evidence. Do not multiply full-suite gates, broad reviews, or source
rediscovery for every internal checkpoint.

## 2026-10: Binary protocol isolation is a build configuration property

**Context.** The H1.4a gateway plan initially required that USB/UART0 carry
binary COBS/CRC protocol data and proposed removing application `ESP_LOG`
calls as the check.

**Failure mode.** Source-level log removal cannot prove that ESP-IDF framework
or bootloader console output is not still assigned to the same UART. A valid
packet stream can then be contaminated outside the application source that was
reviewed.

**Correction.** The firmware plan now names the required console/log settings
and requires an inspection of the generated build configuration in addition to
the source-level check. It also treats controller overflow, timing ownership,
and reconnect state as explicit evidence rules rather than informal wrapper
details.

**Reusable rule.** For any byte-exact protocol sharing a platform console,
prove the generated runtime/build configuration owns that console exclusively;
absence of application print calls is necessary but not sufficient. Test
recovery and loss semantics at each transport lifecycle boundary.

## 2026-10: A split host protocol must preserve one gateway sequence horizon

**Context.** The H2 gateway emits capabilities, passive CAN observations, and
correlated Arm/target/terminal/Disarm replies from one monotonic event stream.
The desktop bridge routed passive facts through a receive session and H2
replies through a separate control session.

**Failure mode.** After a valid target was accepted and completed, the next
passive fact appeared to skip the two lifecycle replies. The UI honestly
rendered `HostDataLoss(GatewaySequenceGap, Exact(2))`, but the gap was created
by host bookkeeping, not by a lost CAN frame. A second UI projection mix-up
also labelled expected H2 acceptance/terminal facts as “Unexpected TX
evidence”.

**Correction.** Validated H2 result metadata now advances the same
receive-side sequence horizon before the control response is delivered. The
H2 and receive-only report projections use their respective fact mapping. The
regressions prove both that result positions do not fabricate a later gap and
that H2 labels acceptance as controller evidence, while receive-only retains
its anomaly label.

**Reusable rule.** When one device sequence spans several host handlers, make
exactly one component own the sequence horizon and advance it through every
validated packet category. Preserve a visible loss/fault for a real gap; never
silence it merely because a UI path was involved. Convert an observed physical
surprise into the smallest deterministic regression before repeating the bench
run when the boundary can be simulated.

**Limits of this evidence.** The tests prove packet/order bookkeeping and UI
projection, not that the ESP32 or CAN bus dropped nothing during a specific
physical run. H3 retains opt-in overload/reset experiments and durable run
diagnostics for that evidence.

## 2026-10: Host reconnect is not necessarily a device reboot

**Context.** Reopening the ESP32 USB-UART port left the gateway running with
the same boot ID. Passive diagnostic inspection found valid motor status and
heartbeat packets, but capability requests received no reply.

**Failure mode.** The portable session accepted a capability request only
while disconnected. Its tests exercised a gateway-side disconnect, not a new
host attaching to an already-active gateway. The new host could not interpret
the ongoing stream, so the UI correctly kept Arm unavailable.

**Correction.** An active, read-side capability refresh preserves capture,
grant state, and pending controller outcome. Focused review additionally
identified that immediate replies must not overtake older queued observations;
tests now cover the emitted packet order, not just each packet independently.
Capability readback never authorizes a CAN command or silently resets control.

**Reusable rule.** Test host lifetime and device lifetime independently:
fresh host / same boot, fresh boot / same host, and failed writes. Validate
wire order across immediate replies and queued evidence. Convert the actual
observed boundary into a deterministic regression before repeating HIL.

**Related test-harness correction.** Expected-failure tests that source a
shell helper must isolate an `exit`-using production guard in a subshell;
otherwise the first negative case exits the suite before later assertions.
The physical-flash contract now reaches both bootloader and partition-table
mutation checks rather than aborting at the first one.

**Limits.** Host tests do not prove the newly flashed image, serial reconnect
on every board, physical command/status response, or safe servo behavior.

## 2026-10: Raw inspection does not fulfil a promised signal summary

The passive-snapshot review found that the CLI discarded the analysis after
extracting raw facts, omitting its promised fixture position. The repair keeps
the application analysis and renders its continuity-aware historical values.
A binary-level regression covers valid status, an extended-ID near miss and
valid status followed by loss; exhaustion also renders values unavailable.
Check each user-visible acceptance claim at its presentation boundary rather
than assuming a successful storage round trip proves the operator output.
Historical fixture values still do not establish freshness or shaft motion.

The same slice's full gate exposed a test-directory collision when two
round-trip tests allocated paths in one wall-clock tick. Test output names now
include process identity and a per-process atomic attempt counter, with a rapid
allocation regression. Do not use timestamp resolution alone to isolate
concurrent filesystem tests.

## 2026-10: Announce recovery paths before capture can fail

The incremental-capture review found that writer creation failures omitted the
selected destination, although creation can leave a partial directory. A small
red-first command-boundary regression now proves the error includes that path.
Startup also announces it before serial intake, so interruption need not reach
normal cleanup to tell an operator where to look. A partial creation may not
be readable; reporting the path must not promise a recoverable recording.
Check startup and creation failures as well as failures after recording begins.

## 2026-10: Enumeration dependencies can hide probes and panics

The device-listing review found that pinned `serialport` 4.10.1 expects readable
Linux sysfs and can panic if that metadata is unavailable. Its optional libudev
enumeration branch can also open serial8250 ports to probe them. Default
features remain disabled; the adapter converts enumeration errors and unwinding
panics into provider-unavailable, with an injected failure regression. It does
not mutate global panic hooks; abort-on-panic builds cannot recover this way.

Inspect dependency implementations and enabled features before claiming an
operation is passive. Distinguish unavailable enumeration from an empty list;
USB metadata and endpoint presence do not establish firmware, role or protocol.

## 2026-10: Test serialized DTO fields, not only Rust values

The browser chart walkthrough exposed an existing trace DTO mismatch:
Serde's enum `rename_all` renamed variants but not their struct fields.
The frontend expected `messageName`, received `message_name`, and displayed
`undefined`. A red-first serialized-JSON regression now checks the actual
frontend field and the enum uses `rename_all_fields`.

When a UI consumes a serialized DTO, inspect its wire shape as well as its
typed source. A Rust projection test and a frontend test with hand-written fake
objects can both pass while disagreeing at that boundary. A real read-only
preview helps expose it; browser screenshots still do not prove native or
hardware behavior.

## 2026-10: Synchronize fault consumption, not an old poll entry

Background recording review caught a scheduling-dependent test: a notification
that a poll started could be stale by the time a fault was queued and Stop was
requested. Cancellation could skip the intended fault. Queue fault input before
the first poll or wait for an explicit consumed/closing acknowledgement. For
in-flight cancellation, observe the actual cancellation flag before releasing
the batch. Timeouts are deadlock guards, not proof of event order. See the
[background-owner regressions](../../crates/cansim-application/tests/background_recording_contract.rs).

## 2026-10: Real-worker progress is not a deterministic handshake clock

Startup-replay review found an exact one-request assertion around a real worker
with scripted input. Descheduling before the capability reply is consumed can
legitimately cross a retry deadline. The worker test now permits only the
documented bounded, identical capability requests and still rejects any Arm/TX
write. Exact retry timing and cessation remain checked in the supplied-clock
adapter tests. Use wall-clock waits only as progress/deadlock guards; do not
infer deterministic retry counts from an apparently fast fake-I/O sequence.
This correction changes test expectations, not production policy or HIL proof.

## 2026-10: Shell assertion sensitivity must be checked on the supported shell

The analyser launcher's mutation check removed its no-scan flag, but the first
contract still printed PASS on macOS Bash 3.2: a bare failed `[[ ... ]]` did not
stop the script under `set -e`. Explicit failure paths now make every assertion
fatal. The same omitted flag then produced exit 1; restoring it passed.
Do not treat `set -e` as a portable test assertion mechanism. Check a meaningful
mutation on the actual supported shell, without invoking real hardware. This
lesson does not claim a repository-wide shell audit or a physical scan test.
Focused follow-up also found that command substitution inside a string assertion
can hide a nonzero launcher exit when stdout matches. Check command success
separately before comparing output; fake-frontend failure tests now cover both
guarded launch modes.

An offline-tool review additionally found a relative executable path could
validate the current-directory file but run a different PATH binary after
`Path('./tool')` stringification. Resolve explicit paths before validating and
executing them; test a relative override with no same-named tool on PATH.
This closes the helper identity gap, not physical device identity.

## 2026-10: A failed worker and a released native lease are different facts

The native H1 binding review found a no-worker failure edge: thread creation
refusal leaves a Failed application attempt without a join handle, while native
gateway ownership still requires explicit Stop. Forget could erase its only
release token and permanently block other gateway sessions. Native Forget and
Reopen now check that separate lease; health exposes both lease-held and
join-pending facts. A red-first state-model regression exercises the exact
Failed/no-worker/lease-held combination without exhausting OS threads.

When layering resource ownership, enumerate terminal-with-resource states,
not only active-worker states. Test metadata deletion and read-only reopen as
well as Start/Stop. The model regression does not prove actual OS thread-spawn
failure behavior. See the [binding plan](../plans/native-h1-recording-binding.md).

## 2026-10: Check numeric conventions across the whole JSON document

Diagnostic-summary review found bitrate serialized as a JSON number although
the projection documents all quantities as exact decimal strings. Large-clock
tests alone did not catch this smaller quantity. A red-first regression now
checks both capability projections and recursively permits numeric leaves only
at the schema version. When a wire contract has a global scalar convention,
test it over the whole document as well as representative field values.

## 2026-10: Producer and consumer lifecycle tests can disagree in combination

Startup source analysis found gateway refresh intentionally drains older events
before its capability reply, while a fresh host intentionally rejects events
before correlated capabilities. Each side has passing tests; their composition
still lacks a fresh-attachment boundary. Include producer guarantees and
consumer assumptions in the existing evidence matrix, and exercise their real
interaction, not only matching fakes. This identifies a supported software
mechanism, not the exact historical HIL event or older malformed-byte cause.

The [actual-C composition regressions](../../crates/cansim-application/tests/gateway_startup_composition_contract.rs)
now prove fresh-host rejection versus valid established-host refresh and the
application's no-write fault latch. A tiny original
[recording-derived prefix](../../hil/fixtures/warm-attach-2026-10-15-prefix.md)
protects the successful near miss separately from a derived ordering fault.
An architectural assumption is testable: assert the observable ordering,
identity, state mutation and authority rules at the real boundary. More unit
tests of either half alone would not establish their agreement.

Treat **reproduced**, **contract decided**, **runtime repaired**, and **HIL
verified** as separate milestones. At this checkpoint only reproduction and
the [new session direction](../adr/0011-explicit-gateway-capture-sessions.md)
are established. Existing behavioural-dependency checks already cover this;
no new review tier, mandatory document or blanket suite is added.

## 2026-10: Stop at the fault when checking propagation

The guarded-result owner test initially fed Unknown followed by another packet.
That later packet exposed the inner admission latch and could mask a missing
immediate failure transition in the outer owner. The
[composition regression](../../crates/cansim-application/tests/session_v2_guarded_observer_contract.rs)
now also ends the producer exactly at Unknown. Removing TX-concern propagation
fails that case; restored propagation passes. Test both the fault boundary and
its healthy-tail neighbor when a consumer must react immediately, rather than
asserting only a final state after further traffic. This is software evidence,
not a new hardware incident or full guarded command/audit acceptance.

## 2026-10: Idempotent replies can cross a pending lifecycle boundary

RX runtime review found the host rejected an exact cached Ready while waiting
for Stopped. An earlier Start retry can legitimately yield that reply before
the device processes Stop. A red-first regression now consumes actual C runtime
output in that order. Exact current Ready is a no-op in Capturing and Stopping;
changed fields/identity, closed captures and first-fault latches stay protected.
When testing idempotency, include an earlier reply arriving during the next
pending phase, not only duplicates inside their original phase. This is a
software composition guarantee, not serial scheduling or deployed HIL proof.

## 2026-10: Preflight must include separately owned pending work

Guarded-v2 review found two P2 gaps between the reused H2 policy and its owner.
Expiry invalidated the policy but left the owner's pending request available
for silent overwrite after re-arm. Fresh Start preflight also omitted the
sequence/capacity consumed by canceling that request, so an Exhausted refusal
could follow already-mutated intent/authority. Red-first C regressions now
require a correlated Expired outcome for the original request and reserve
cancellation plus the new Ready floor before mutation. Full-queue refusal is
the capacity near miss. Review wrappers' separately owned pending state and
all preparation costs, not only their delegated policy's return code. These
are software guarantees, not deployed controller or hardware acceptance.

## 2026-10: Pre-dispatch provenance survives read fragmentation

The v2 receive-owner review found that draining every complete packet before
Start was insufficient: the same read could include only the prefix of an early
Ready. Its remaining bytes later passed correlation and incorrectly established
scope. An actual-C-byte regression withholds the real reply and tests every
Ready prefix cut across dispatch; it failed before the repair. The owner now
keeps that packet bootstrap through its delimiter without resetting away raw
evidence. The positive near miss admits a genuinely post-dispatch reply.
For request boundaries, test partial messages crossing dispatch as well as
complete early/late messages. This is software ordering proof, not USB timing
or historical HIL root-cause closure; no extra review tier is needed.

## 2026-10: Seal completion only after the last fallible write step

Incremental-v2 plan review highlighted a preventive finalization risk: unlinking
the pending marker before another fallible sync/check could leave a clean-looking
footer after failed finish. The writer now makes unlink its last fallible step.
Private seam regressions retain the marker and hide the terminal receipt after
fully written footer/sync or seal uncertainty; subsequent append/finish refuses.
Test failure after visible bytes, not only short writes. This proves the failure
policy in software, not real disk-full, directory-sync or power-loss durability.

The guarded-audit review extended this same rule: verify the owned pending
header before publishing a footer, not only before unlinking it. Deleted or
altered markers must refuse before footer bytes are written. Reader absence
checks use link metadata: a dangling pending symlink is still a marker, not
proof of completion. Red-first deleted/altered/dangling-marker regressions
prevent a failed finish reopening as Finalized. This does not promise safety
against hostile concurrent filesystem replacement.

## 2026-10: An exact entry receipt needs content as well as identity

The asynchronous audit regression initially accepted a real writer's ACK for
the expected run/index even when that writer had appended different content.
The test failed before adding exact canonical bounded content to the opaque
receipt. Wrong-file, wrong-index and foreign-worker cases are separate near
misses; none substitutes for this same-identity/different-content check. Use the
real provider to produce a plausible but wrong receipt, rather than only a
mock success boolean. File sync proves the selected local append boundary,
not live permission or power-loss durability. This refines the existing
provider–consumer verification rule, not a new mandatory review tier.

## 2026-10: Revalidation time belongs after the persistence barrier

The guarded-owner test moves the clock across expiry immediately after its
pre-ACK sample. The initial implementation sent the command; a final fresh
sample after receipt lookup prevents that write. A second red-first case keeps
clean capture Stop distinct from source failure. Test the exact transition,
not only an already-expired input or final closed state. These are software
ordering regressions, not hardware timing or actuator-stop evidence.

That review also found a pairwise-agreement trap: Ready and audit both agreed
on configuration B while discovery still reported A. The new regression changes
both downstream values together; attachment now compares all retained discovery
and Ready scope/profile fields before control readiness. Matching two consumers
of the same changed value is not independent agreement with its provider.

## 2026-10: Expected failure must not suppress the diagnostic report

The recording load probe originally propagated the same latched writer failure
from its cleanup call, discarding the healthy source outcome and recoverable
prefix it was meant to report. A real delayed-overflow regression reproduced
this. Join cleanup, retain the original failure, and obtain the independent
passive snapshot; do not equate cleanup failure with missing source evidence.
Success-only or mutated-report tests cannot prove this failure-reporting path.
The same-open diagnostic harness additionally exposed an overall JSON success
flag that ignored required raw/archive export failures while the process exited
nonzero. Its regression now distinguishes source success from overall evidence
export success. Structured status and exit semantics must agree for AI/CLI
consumers; diagnostic success must never replace the original source failure.

## 2026-10: Reserve evidence for the request's actual effects

The late-Disarm review found that a wrong token reserved both cancellation and
reply space despite being unable to cancel the pending target. With one slot
free, that caused a Capacity fault and revoked an unrelated retained grant.
A red-first Rust gateway regression now preserves that grant/intent and emits
only the rejection; the matching-token near miss still reserves both outcomes
before mutation and fails closed if they cannot fit. Validate the identity
used by capacity preflight as well as the identity used by mutation. True
evidence exhaustion remains a source fault, not permission to drop evidence.

## 2026-10: First cause and diagnostic-output safety are different latches

The Rust first-fault review found that reducer failures could latch before the
platform handler, preventing passive diagnostics from being enabled. A second
gap let a later successful clock read mask the failed clock that caused the
fault. Red-first real reducer/query and clock-availability regressions now
retain the cause while allowing passive non-write diagnostics; a separate
permanent uncertain-output fence prevents later calls from reopening a failed
write. Label handler time and post-detection counters honestly, rather than
claiming electrical-event timestamps. This improves observability, not fault
recovery or proof of the historical physical trigger.

## 2026-10: File validation must not open a device before rejecting its type

The workspace reader initially checked `is_file` only after `File::open`.
That can open a serial device (and disturb control lines) or block on a FIFO
despite a later rejection. A local FIFO regression with a bounded test-child
timeout fails before the fix. Preflight regular-file metadata, reject symlinks
and retain a descriptor check; a nearby valid file still succeeds. Metadata
checks alone are not an adversarial pathname-race sandbox. Never use actual
serial hardware as the negative test for an offline file reader.

The later cyclic-workspace gate exposed a blind spot in that test's timeout:
executable startup can consume its budget before the reader runs. The bounded
FIFO check now calls the exact shared reader on a worker inside the already
started test process. Regular-file/symlink CLI cases remain end-to-end. This
keeps blocking detection at the file boundary without equating process startup
latency with a device open; runtime validation is unchanged.

## 2026-10: Scheduler phases do not replace receipt eligibility

The cyclic motor plan review identified same-phase registration order as a
trap: a new periodic Input transmission can run before an older Input receive
wake-up at the same timestamp. Draining a whole mailbox there can apply the
new frame one plant tick too early. Group commands by their strictly-future
eligible tick, and drain only that wake-up's batch. The period10 regression
sends A at10, stages B, then requires raw B at20 while status still reports A;
B applies at30. Check coincident deadlines as well as ordinary period spacing.
One scheduler/phase order remains necessary, but it does not alone prove every
fixture's sample-and-apply semantics. This is virtual software evidence, not
wire timing or historical ESP fault diagnosis.

## 2026-10: Do not infer a disposition from an unversioned error alone

The fault-latch review found that an unchanged diagnostic wire schema allows
any nonzero status error. An internal sentinel therefore collides in principle
with older or foreign producers. Keep the raw value, label the interpretation
as ambiguous without producer identity, and test that near miss. Do not treat
an optional status query as safe to run before preserving the original fault.

## 2026-10: Successful bootstrap does not exclude a panic on a shared UART

The panic-console review found that the receive parser can tolerate bootstrap
framing errors and a rapid reboot can evade a coarse heartbeat threshold.
Consequently a normal session receipt alone is not a panic-free proof. Preserve
the full analyser segment, check decoded UART for named panic/reset signatures,
and stop on decoder uncertainty. Unknown or unprinted faults and segment gaps
remain outside that check; never claim detection of every reset.

## 2026-10: Recheck deadlines after potentially slow readiness inspection

A pre-launch gate can expire while reading or parsing its readiness evidence,
even if it was still valid immediately before inspection. Recheck the monotonic
deadline and source liveness after inspection and directly before launch; test
with an injected clock that advances inside the inspection. A launch timestamp
still does not establish when a later serial open occurred.

## 2026-10: A stream reader is not a supervised live acquisition

An analyser stdin reader can preserve a bounded prefix and read-completion
timestamps without controlling its upstream process, storage stalls or device
cleanup. Keep that as an offline-only checkpoint until child ownership and
cleanup have separate tests. Exact delivered bytes do not prove upstream
integrity, sample freshness or host/device clock alignment.

## 2026-10: An AI validation operation needs discoverable input

The virtual-project review found that a validation tool exposed a JSON string
but not the document shape, leaving a client without repository access unable
to construct valid input. Publish a bounded complete example or schema through
the tool itself, then test retrieving that exact example and sending it through
the actual validation operation. A guide alone is not tool discoverability.
The configured-history review reinforced this for query tools: update the user
reference and bundled workflow together, including exact handle substitution,
units, pagination and absence semantics. Exercise the bundled example through
the real bridge after substituting its completed Open ID.

Separate catalog tests also exposed a potential same-clock temporary-root
collision. Generate test roots with process identity, clock and a per-process
counter; force an equal-clock pair in the regression. The observed AlreadyExists
alone does not prove that its cause was a shared clock tick or exclude stale
paths across process lifetimes.

Process-ID-only audit-test directory names later failed when paths already
existed. Claim test directories atomically with a bounded collision fallback,
preserving all pre-existing content; a regression seeds the collision and
checks its marker survives. PID reuse is a possible explanation for the
original failure, not a proven historical cause.

## 2026-10: Raw fixture evidence needs its interpretation identity

The multi-network motor review found that a report could contain valid raw CAN
IDs and bytes without identifying the fixture version that gives them meaning.
The older `motor-v1` and `motor-target-v1` use distinct contracts; topology and
project revision do not select a codec. Include the behavior profile and fixed
publication setting in the report itself, and verify the application, API and
desktop all retain the identity. This does not turn a transient report into a
recording or prove hardware behavior.

## 2026-10: Inject the intended audit failure, not an unrelated in-flight fact

A synthetic guarded-control test enabled a sink-wide failure after observing
an Arm grant, while that grant's required audit evidence could still be queued.
One diagnostic repeat showed the earlier evidence failing and the selection
guard correctly refusing a queued Target. To test the intended Target-intent
failure, restrict the test-only injector to the next intent and verify the
earlier Arm evidence persists. Never weaken the selection guard or retry the
action to hide an authority transition. The original gate log lacked the entry
identity, so the diagnostic repeat does not prove its exact cause.

## 2026-10: Queued UI handlers can outlive the values they captured

Panel authoring review found that an edit and an older Preview or Save handler
can be queued before React rerenders. A handler that reads a current generation
but closes over old input can label stale values as current. Bind preview to its
rendered input generation, check it synchronously at admission, and bind Save
to the validated preview and current destination. Regression tests invoke old
handlers after queued edits and cover delayed results. Disk writes also run off
the UI thread and report partial creation without overwriting or deleting it.

## 2026-10: Discard does not make failed evidence exact

Recording replacement review found that changing an attempt's state from
`failed` to `discarded` could erase the UI's lower-bound wording even though
the failure remains. Derive write-count certainty from retained failure as well
as lifecycle state, and show finalized fact counts only for saved recordings.
Tests cover failed and healthy discarded attempts separately.

## 2026-10: Preserve input bytes when a digest identifies a source

The matrix explorer review found that the browser's default UTF-8 decoder
strips a leading BOM, so a desktop-selected file and the same inline MCP
document could produce different source digests. Preserve the marker when
decoding and test the actual native and MCP paths against the same bytes.
The digest identifies those source bytes, not schema validity or trust.
The later trace-label review found the same default decoder in a second local
file entry point. Matching workflows must preserve bytes consistently at each
entry point, not only in the first viewer; its real component file-input test
now covers the marker too.

## 2026-10: Name the scope of a filter beside linked views

The virtual trace filter review found that a control above both interpreted
and raw tables could imply both were filtered although only the raw table was.
Place and label the filter at its actual table, explicitly name unaffected linked
views, and test both at once. A selected row hidden by a filter is different
from a row that has left the loaded window; test both transitions without
changing the underlying selection or evidence.

## 2026-11: A timed-out read still owns its admitted resources

Saved-recording review found that dropping an admission after a slow or lost
reply could leak a bounded native inspection slot. Preserve the exact job
through polling errors/timeouts and retain an acquired reader handle before
validating its page. Settle that job before another admission; close the handle
explicitly without deleting evidence. Regression tests cover delayed completion,
lost polls and malformed pages, plus repeated native open/release beyond the
concurrent-reader limit. UI dismissal is not cancellation or resource release.

## 2026-11: Release closed owners without losing their only evidence

A joined attempt can still own the only copy of a failed setup receipt or of
bounded raw history. Write, sync and verify the archive before removing its
handle. Preserve the attempt if archival fails, and never release an uncertain
operation to manufacture capacity. Test eight failures, release, then a ninth
fake opening. Also test an archive write failure and a stale handle after the
replacement opens.
## Capture readers must enforce the producer's record boundaries

For a finite console or debugger export, a matching count alone can combine a
previous boot's record with the next capture, or hide an omitted error event.
Start at the actual summary, validate ordered record indexes and retained byte
counts, and retain the original log. Exercise a truncated capture joined to
the next boot and an omitted interrupting record as near misses.

## 2026-11: Linearize revocation against software admission

A final boolean check before a driver call leaves a check-to-call race: another
thread or interrupt can revoke between the two. For a finite operation, use one
atomic gate to order reservation against closure, and preserve closure when
releasing the reservation. Name the limit precisely: a call reserved first can
still reach the SDK or bus after revocation. Count software reservations, SDK
acceptance and completion separately; keep buffers alive through uncertainty.
Test closure before reservation, after reservation and inside the driver call.
Never solve this by disabling interrupts around a potentially blocking SDK call.

## 2026-11: Recheck cancellation between blocking operations

A loop-level cancellation check does not fence every operation within that loop.
A Stop write can block while Shutdown or a lifetime deadline arrives; recheck
after it returns before starting a separate read. Test with the exact write
blocked, then cancel, release it and assert no additional I/O or invented Stop
confirmation. Keep already-entered operations distinct from unstarted ones.

## 2026-11: Make regression reports independently interpretable

A ticket verdict needs usable implementation identity and explicit fault/evidence
intervals in both machine and human views. An optional unset build field is not
identity. Label source-profile hashes separately from executable hashes, and
show omitted ranges/counts beside an inconclusive verdict. Test the producer's
real report through the frontend and API rather than relying on a plausible
handwritten report fixture.

## 2026-11: Test queued client revocation at actual admission

The capture integration review required more than launch-flag checks: an
already-queued request can cross a later access change. Pause an actual bridge
Start immediately before the application admission lock, revoke its connection
or replace/disable the workspace, then release and assert zero provider opens.
Also test the inverse ordering: work already admitted stays attributable and
revocation must not fabricate Stop. Passive UI polling may update observations,
but must not acknowledge uncertainty from a lost control reply; only an explicit
recovery action clears that presentation latch.

## One-shot attempt owners cannot be copied — 2026-11-14

The Jira publication review found that deriving `Clone` on a prepared attempt
copied its state, allowing a second copy to submit after the first completed or
became uncertain. Keep inert snapshots/DTOs copyable, but make submission owners
non-cloneable unless every copy shares the same admission and terminal state.
A compile-fail regression plus the original repeated-submit test closes this
boundary; it does not claim persistent deduplication across newly prepared drafts.

## Historical selections and API summaries (2026-11-15)

An Open request must clear or explicitly retain the identity of a previously
displayed artifact: a failed selection must never look like successful evidence
for the newly selected file. A bounded API summary is not complete historical
access; pair omitted-row counts with paging on the exact immutable Open result.
Configured archive regressions cover failed A→B selection and original rows
beyond the 128-row summary through the attached bridge.

## Transport bounds include escaped input (2026-11-15)

A maximum-row report test also needs the largest valid escaped input when that
input is echoed. MCP text plus structured content can duplicate and re-escape
it. Scenario reports therefore retain input digests, with client-side digest
verification, while validation/export returns the original document separately.
The real-bridge regression combines a 32768-byte newline-padded recipe, 32
assertions, long source identity and 1024 original rows.

## 2026-11-16 — Compact controls must retain operational limits

Moving explanation behind Help initially hid that expiry requests host closure
and does not confirm device Stop. The focused review caught this before merge.
Keep that short operational constraint beside the duration and Stop controls;
regress its presence outside collapsed details. Secondary explanations can
collapse without making the primary lifecycle misleading.


## 2026-11-16 — A new frame profile needs every preparation boundary

The attached bridge FD test exposed a preparation helper still deriving the
legacy motor workspace from a v4 configured bench. Keep execution profiles
explicit: validation can succeed while a different execution route must refuse.
Test preparation and old entry points as well as the new runner. Carry frame
form and flags through archive/history readers, and test maximum-size rows over
the actual transport rather than relying on row-count bounds alone. Bundle a
runnable example with AI guidance so the executable does not need the checkout.


## 2026-11-16 — Subprocess deadlines include output owners

A process wait timeout does not bound a tool when a descendant keeps stdout or
stderr open and reader joins wait forever. Bound the entire process/pipe lifecycle
and clean up the owned process group. Test a parent that exits before its child,
not only a direct sleeper. Refuse unsupported platform cleanup explicitly rather
than claiming portable timeout behavior from a successful local run.
