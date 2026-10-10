# S2b incremental H2 state before the duplex worker

Branch: `codex/incremental-h2-state`; base: `2d0ee655a4efdfde8ad957c2d7ed9cd012ac51b3`.
Parent track: [shared live session](shared-live-session.md), after integrated S2a.

## Bounded outcome

Extract the existing Arm/Move/Disarm lifecycle into one internal reducer shared
by the finite session and a new incremental live state. The old session stays
finite and keeps its API/retention semantics. The new state uses S1 rolling
raw projection plus bounded response display and constant-size capability,
status, controller-result and first-fault state. No control decision scans an
evictable page. This is S2's prerequisite, not its background worker or native
binding. No serial, filesystem, firmware, UI, generic TX or new protocol change.

The inspection exposed a dependency: simply wrapping current H2 in a thread
would still stop intake at its finite raw/audit caps. Deliver this independently
mergeable reducer checkpoint before concurrency, then build the bounded mailbox
worker against it. No divergent duplicate transmit policy.

## Ready contract

- Shared reducer retains the existing legal states, nonzero checked request
  IDs, one-target grant, response order/terminal TX-ID checks and no retries.
  Dispatch failure changes neither state nor request sequence. Protocol adapter
  remains responsible for wire correlation, grant identity/expiry and sequence
  validation; this reducer consumes already validated typed responses.
- Both paths preview response transitions before mutating state. The finite
  path applies only after raw/audit retention succeeds. The live path applies
  only after source/full scope and raw-reference checks succeed.
- Live raw capacity follows S1 bounds; response display capacity is positive
  and at most 256. Audit display has stable local monotonic sequence and exact
  omitted prefix count. Eviction is projection metadata, never canonical loss,
  persistence or an intake stop condition. Checked exhaustion refuses/latches.
- Live state binds adapter/channel, and learns boot/configuration from accepted
  gateway evidence. Scope transition, explicit loss/fault/disconnect/unknown
  terminal evidence or a reported transport/admission error latches new Arm/Move
  off until a new state instance. First fault survives later successful input.
  Preserve raw admissible tail facts and historical status; fault means current
  status unavailable, not zero, Disarmed or actuator stopped.
- Arm needs exact Classic support and 500,000 bit/s capability. Move rechecks
  capability, fault latch and lifecycle at dispatch. Disarm remains available
  only in existing protocol-valid states, including after a fault. Wrong
  adapter/channel/boot/config response is refused without a fake audit row or
  control transition. Scope fault never invents confirmed Disarm.
- Full immutable raw links identify capability/status/controller facts even
  after display eviction. Controller success and later fixture status remain
  distinct; status does not prove command causality or measured servo motion.
  Status decoding uses the existing fixture codec and complete CAN identity.
- Transport fault detail is bounded to 1024 UTF-8 bytes; no diagnostic string
  accumulation. Caller queries are passive. No OS clock or simulated clock is
  introduced; preserve device/host provenance.

## Evidence matrix

| Claim | Focused evidence / near miss | Unproven |
| --- | --- | --- |
| One lifecycle policy, unchanged finite behavior | Existing finite H2 tests, illegal response order, port failure and raw/audit exhaustion atomicity; inspected shared terminal-ID guard | Actual adapter/firmware TX |
| Long intake cannot exhaust display history | Over 10,000 supplied observations through one-row feed; retained capability/status and explicit omissions | Worker scheduling, continuous recording and elapsed-time soak |
| Audit eviction cannot erase authority | Full fake lifecycle through one-row response cache, stable sequence/omission | Durable command audit and native UI |
| Failure blocks new requests but preserves Disarm | Fault -> later valid input -> refused Move -> explicit Disarm; foreign full scope and first-cause tests | Physical recovery or stopped actuator |
| Status is a derivative, not controller proof | Extended identifier near miss retained raw but not decoded; result/status separation using the existing codec | ARXML, measured shaft position and causality |

One targeted independent review of lifecycle extraction, scope/fault lifetime,
mutation order and false completeness. Focused TDD first, then core final gate
and affected desktop regression tests once. No frontend/HIL actions.

- [x] Shared reducer and incremental state TDD.
- [x] Existing finite-session integration and regression preservation.
- [x] Review/gates/docs; verified code ready for integration.

Resume: inspect Git and [current-work](current-work.md), then
`cargo test --locked -p cansim-application --test physical_motor_h2_contract`.
After integration: S2 bounded command mailbox/autonomous owner, not S3 recording
or S4 native binding yet. Do not enable hardware because these software tests pass.

## Execution evidence

Tested code checkpoint: `37ed5b2472e4215c17f0ef03872ee265fa306109`.
Any following receipt-only commit changes Markdown, not product behavior.
[PR #11](https://github.com/floewald/cansim/pull/11) carries this bounded outcome;
verify integration before the next worker branch. If already merged, do not
repeat this checkpoint or reuse the completed branch for new behavior.

- Six initial live scenarios failed against the scaffold before implementation.
- The H2 contract suite now passes 18 tests (seven preserved finite tests,
  eleven new regressions). Two new private checks exercise checked request-ID
  and response-sequence exhaustion without billions of inputs.
- Review found one P1: adverse values inside health/controller/terminal variants
  did not latch. The cache-one regression failed red, then passed after the
  correction; healthy Ready/Running is the near miss. The same reviewer closed
  the finding with PASS and no remaining P1/P2 within the named risks.
- `cargo xtask check` PASS (formatting, warning-free lint, deterministic core
  tests and 139 Markdown files). Affected desktop suite PASS (39 tests).
  `git diff --check` PASS. One review P1 closed; no remaining P1/P2.
- No frontend, native-window,
  firmware, physical CAN or actuator evidence is claimed. The worker and writer
  still need their own implementation/acceptance checkpoints.
