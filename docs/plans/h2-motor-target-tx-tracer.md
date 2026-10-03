# H2 guarded motor-target TX tracer bullet

## Outcome

Prove one isolated, physical causal loop without creating a generic CAN sender:

```text
operator selects gateway/channel and arms
  → Cansim sends one valid `motor-target-v1` target command (initial demo: 725)
  → gateway reports typed acceptance and terminal controller result
  → motor ECU publishes status/heartbeat
  → Cansim retains source-aware command/result/observation evidence
  → operator disarms
```

## Fixed scope

- Exactly standard Classic CAN data `0x100`, DLC 3, as defined by
  `motor-target-v1`; target is `0..=1000`, enable bit is valid, and reserved
  bits are zero.
- One selected ESP32 gateway, one selected channel, fixed 500 kbit/s profile,
  and one isolated two-board bench.
- Arm, disarm, and `Apply target` are distinct application actions. A lease is
  short-lived, bound to gateway boot/configuration/adapter/channel, rate-limited,
  and checked by the gateway immediately before controller enqueue.
- Every accepted/rejected/unknown controller outcome stays a typed fact beside
  observed status frames. No action is retried automatically.

## P2 wire grammar

`TxRequest` remains a version-1 envelope with a nonzero correlation ID. Its
payload begins with one operation byte and deliberately has no generic CAN-ID,
frame-form, DLC, or arbitrary payload field:

| Operation | Body |
| --- | --- |
| `Arm` (`1`) | no additional bytes; lease duration is fixed by gateway policy |
| `MoveTo` (`2`) | 16-byte grant ID, target `u16` little-endian, enabled byte `1` |
| `Disarm` (`3`) | 16-byte active grant ID |

`TxResult` uses the same nonzero request correlation and begins with the normal
33-byte gateway metadata prefix. Thus controller acceptance and terminal
result remain ordered, scoped physical evidence, rather than an un-timestamped
host acknowledgement. The response body is one of grant issued, accepted with
gateway-assigned TX ID, rejected with a typed reason, or terminal result with
that TX ID and a typed controller outcome. A terminal success does not prove
that the motor ECU acted; later observed status is the separate causal evidence.

The response tag is `1` grant (`grant[16]`, expiry `u64`), `2` controller
accepted (`tx_id u64`), `3` terminal (`tx_id u64`, outcome byte), `4` disarmed
(no body), or `5` rejected (one typed reason byte). Rejection reasons are
not-armed, grant mismatch, expiry, command already consumed, invalid request,
controller queue unavailable, or controller fault. A rejection is a valid,
timestamped gateway fact—not an absent response or a fabricated controller
outcome.

**Current checkpoint:** the Rust host codec and portable C core both validate
the restricted request grammar. The portable C core can also build the
correlated arm-grant, controller-accepted, and terminal-result payloads and
can admit only one parsed target for an active short-lived grant. Its explicit
H2 runtime mode now proves an ordered Arm → exact fixed-frame enqueue intent →
controller accepted → terminal → Disarm flow with a host callback; the default
runtime still rejects every `TxRequest`. A separate, explicit-port Rust serial
bridge now drives the same host state machine and retains ordered arm, accepted,
terminal, rejection, and disarm responses without offering arbitrary frames.
It is not opened by the CLI; the desktop can open it only through the explicit
guarded lifecycle described below. A separately built `h2-tx` ESP-IDF gateway
profile now enables only that same H2 state machine, exact `0x100` /
DLC-3 target enqueue, and controller terminal alerts. It has a distinct
manifest-bound build/flash path from the receive-only image and was
compile-checked against the verified GPIO profile. The isolated gateway and
motor-ECU images have since been flashed, and the motor-ECU boot was observed;
the shared application/USB/CAN/ECU target/status/Disarm loop has since been
[HIL verified](../../hil/fixtures/h2-guarded-target-2026-10-02.md). Native-window
operation, fault/recovery experiments and durable live recording remain
separate open checks; this evidence is not a generic physical-TX claim.

**Application checkpoint:** an application-owned H2 session now retains the
complete gateway lifecycle in a bounded audit lane. It keeps grant, controller
acceptance, terminal outcome, rejection, and disarm typed and source-aware;
acceptance/terminal also link to the bounded raw physical-history lane. It owns
the only arm → staged-target → disarm request state and correlation IDs, and
uses an inward port that the already-guarded serial adapter implements. A port
write failure leaves application state and correlation unchanged; control
requests have no automatic retry. The application itself still opens no serial port. The desktop command
boundary now constructs this session after an explicit port selection, renders
its bounded audit and raw evidence, and exposes only Arm, one validated target,
and Disarm. It never accepts a caller-composed CAN frame. The H2 gateway image
is flashed only to the isolated bench; the UI's complete HIL run remains open.
A bounded repeat of the correlated capability request is allowed before
capability evidence arrives, because some USB-UART boards reset when their port
is opened. That retry is not an arm, target, or CAN transmission. Desktop
compilation and host session tests still establish only the guarded software
boundary.

## Non-goals

- Raw-frame editor, arbitrary IDs, cyclic sends, CAN FD/XL, LIN, vehicle use,
  or generic scripting TX. Those are deferred to H2a.
- Authentication, multi-party approval, actuator deadman behavior, exact wire
  timing, or a claim that disarm cancels a command already accepted by the ECU.

## Execution checklist — H2 to first MVP evidence

This is the current working checklist. A checked item has local evidence only
unless it explicitly says **HIL verified**; hardware remains opt-in.

- [x] H2 protocol and policy: fixed 500-kbit/s Classic-CAN capability profile,
  explicit selection, correlated Arm → one target → Disarm lifecycle, and no
  raw-frame composition.
- [x] H2 desktop tracer: selected source, authority state, staged target,
  bounded audit lane, and raw physical facts are rendered.
- [x] USB-open resilience: repeat only the read-side capability handshake; do
  not retry Arm, target, or Disarm.
- [x] Host-reopen regression: an already-active gateway answers a fresh
  capability query without arming, resetting the grant, or losing pending
  controller evidence. Older queued evidence must precede the reply on UART;
  a capability refresh does not recover an unknown control grant.
- [x] Regression: lifecycle results advance the one shared gateway sequence
  horizon, so accepted/terminal evidence cannot fabricate a later sequence-gap
  warning. H2 reports label those facts as controller evidence; receive-only
  reports retain their anomaly wording.
- [x] H2.1 diagnostic run summary: application-owned, bounded summary of
  selected scope/profile, capabilities, command correlations/audit, retained
  loss/fault evidence, latest motor status, and explicit proved/unproved
  outcomes. The desktop backend maps the typed summary; the current narrow H2
  panel still needs a deliberate information-design pass before it becomes the
  broader workbench HIL view. This starts in memory and has no live-recording
  durability claim.
- [x] H2 diagnostic presentation: show capability state, controller-versus-ECU
  evidence, continuity-valid current versus retained historical status, and a
  segmented sample-order chart. A poll error latches Arm/Apply/editing off;
  empty successful polls cannot silently restore observation continuity.
- [x] H2.2 deterministic diagnostic regressions: the H2 application contract
  covers clean lifecycle plus later status, controller success with missing
  status, retained loss/protocol/disconnect concerns, and foreign or
  out-of-order results. Physical gateway contracts independently prove a real
  forward sequence gap and corrupt/malformed packet boundary. A physical
  surprise becomes such a test where the boundary is reproducible.
- [x] H2.3 guarded application/HIL loop: the isolated bench accepted target
  500, reported controller success, published position progression to 500,
  and confirmed Disarm without diagnostic concerns. See the
  [run evidence](../../hil/fixtures/h2-guarded-target-2026-10-02.md).
  A bounded runner used the desktop's application methods; native UI operation
  still needs the same walkthrough. This is not durable live-recording proof.
- [x] HIL passive reception/reopen checkpoint: corrected gateway flashed at
  revision `6abd4bd`; two six-second sessions each received capabilities and
  72 CAN frames without fault events. Both retained the same gateway boot.
  See the [run evidence](../../hil/fixtures/h2-passive-reconnect-2026-10-02.md).
  This does not complete H2.3's guarded command/status/Disarm proof.
- [ ] H2.4 HIL fault/recovery run: one controlled disconnect/reset or known
  missing-status case proves that the diagnostic summary makes the uncertainty
  visible and that a fresh capability/arm sequence is required.
- [ ] W1–W3 virtual workbench foundation: after H2 evidence is stable, build
  the virtual project read model, basic workbench shell, and linked raw
  trace/signal/chart/inspector views. The H2 panel becomes one guarded view,
  not the overall product navigation.
- [ ] H2a generic physical TX: separately planned only after H2.3 and a
  product/safety decision. It is not implied by the motor tracer.
- [ ] H2b optional servo demonstration: portable mapping and default-off PWM
  integration are host-tested, SDK-compiled and reviewed; the supply/pinout/GPIO
  preflight, verified bench build and actual movement remain open. See the
  [servo checklist](h2b-servo-demo.md).

Use the [H2 run record](../../hil/fixtures/h2-run-record-template.md) for
H2.3/H2.4 evidence. On the current bench, a passive check received valid
`0x101`/`0x102` envelopes but no capability reply after USB reopen while the
gateway retained boot ID `1583886118`. This reproduced the active-session
handshake defect; it was not a complete guarded TX acceptance run.

## Checkpoints and acceptance evidence

| Checkpoint | Claim and focused evidence | Near miss |
| --- | --- | --- |
| P1: typed host request | Application can create only the exact fixture command from a staged target and rejects invalid target/state before adapter I/O. | `1001`, disabled nonzero target, missing arm, or stale gateway scope creates no request. |
| P2: versioned packets | Host/C packet codecs represent arm, grant, target request, disarm, and typed terminal result with correlation. | Corrupt, wrong version, wrong grant, or malformed payload reaches no controller seam. |
| P3: gateway atomic admission | Portable C and ESP-IDF wrapper validate active grant/scope/rate/payload at controller enqueue, clear/refuse queued work on invalidation, and emit typed result. | Expiry/reboot/disconnect/config change/queue-full produces explicit rejection or unknown result, never a hidden send. |
| P4: app/UI trace | Explicit physical panel displays selected scope, arm state/expiry, staged target, result/audit evidence, and linked raw status trace. | Apply while disarmed has no serial request; UI cannot submit raw bytes or another ID. |
| P5: HIL evidence | Guarded isolated run records one arm → target 725 → status progression → disarm in the run record. | Missing observation/result fails visibly; no success inferred from a host request alone. |

## H2.1 evidence matrix

| Acceptance claim | Smallest evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| A diagnostic report keeps controller acceptance distinct from ECU status. | Application test: accepted/terminal with no status is `controller complete; ECU effect unproven`. | A report must never promote controller success to motor-position proof. | A real ECU response on the bench. |
| Real loss/fault stays visible. | Fake/serial test: a genuine skipped stream position or malformed packet is retained as a warning/fault. | Command-lifecycle sequence positions must not fabricate a gap. | Hardware overload characteristics. |
| The report is usable by desktop and later local automation without UI scraping. | One typed application DTO and a thin desktop mapping test. | Unknown source/profile or absent capability remains explicit, never substituted. | MCP/API transport, durable live recording, and access-control policy. |

## Implementation order

1. Extend the existing typed physical and packet contracts with the smallest
   correlated arm/grant/request/result vocabulary; test Rust/C golden vectors.
2. Build the portable C gateway state machine and controller queue seam; keep
   ESP-IDF as a thin TWAI/USB adapter and preserve receive-only safe builds.
3. Add application policy/session orchestration and test it against the fake
   gateway. This creates audit/trace facts before UI work.
4. Add the desktop controls, deliberately restricted to the target slider/input
   and arm/apply/disarm lifecycle.
5. Build, flash, and execute the opt-in HIL run only after the focused tests,
   source checks, and final review pass.

The current H1 receive path remains usable until P3 replaces it with an
explicitly guarded transmit-capable profile. No code in this plan authorizes a
physical flash or transmit operation by itself.
