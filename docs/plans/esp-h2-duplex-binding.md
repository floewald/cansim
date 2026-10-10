# S2 ESP H2 duplex binding and early HIL checkpoint

Base: `2ae11b7a80561b63411ee4c5d55b861753551e65`;
branch: `codex/esp-h2-duplex-binding`.
Parent: [shared session](shared-live-session.md).

## Outcome

Bind the existing H2 serial codec to the merged background owner. Add a small
opt-in terminal bench entrypoint using that same owner, so HIL can validate the
new path before recording/native integration. No hardware action is authorized
by this plan. Keep S3/S4, L1/L2, generic TX and servo acceptance open.

## Ready contract

- Adapter implements the inward duplex port; one poll does one existing
  256-byte read and returns every ordered observation/control/error item.
  Fault items remain visible; valid tails cannot restore Arm/Move eligibility.
- Send initial capability request and at most two identical retries at worker
  times 500/1000 ms. Stop on matching capability. Retry before read so failure
  cannot discard consumed evidence. Never retry Arm/Move/Disarm or reopen/reset.
- Explicit opener selects only the supplied gateway endpoint and sets a 50 ms
  serial timeout. Obtain the existing conservative reservation before opening.
  Do not claim OS exclusion, total write/flush deadline or shutdown guarantees
  from a read timeout; accept actual timing on HIL separately.
- Fixed motor-target-v1 control delegates to the existing guarded codec.
  No raw bytes/IDs, automatic arm, command retry, firmware or native UI changes.
- Terminal bench starts receive-only. Physical access requires explicit port,
  isolated-bench and servo-disconnected acknowledgements. An additional control
  flag enables distinct operator `arm`, `target N`, `disarm` commands. Disallow
  quit while not confirmed Disarmed. A finite run deadline closes resources,
  visibly warning that expiry/lost link does not confirm Disarm or motor stop.
  Input/command queues and displayed pages are bounded. Reuse typed context,
  dispatch receipt, response and raw evidence rather than infer success.
- Preserve HIL as a separate acceptance checkpoint, not a green unit-test claim.
  Fresh role/port, isolated wiring/termination/ground, actuator state and serial
  ownership confirmation are required before any live run. No flashing here.

## Evidence matrix

| Claim | Smallest software proof | Still unproven |
| --- | --- | --- |
| Ordered real codec binding | Encoded capability/frame/error/frame, split reads and idle/read failure; compare ordered items | Electrical CAN and live UART deadlines |
| Capability-only retry bounds | Supplied worker timestamps; exact request bytes/count, late capability and no further retry | USB reset race on these boards |
| Guarded control through one owner | Scripted byte stream responds to real request packets; Arm/target/result/status/Disarm, malformed/uncertain near miss | Real ECU effect, shaft position and recovery |
| Explicit opt-in bench | Argument/command guards and no default TX; capped inbox/page/run, no retry and honest shutdown | Native UI, storage durability, soak/load |

Use TDD, one named read-only review of retry/order/authority and bench accidental
TX, then one final core gate. Desktop is unchanged; no native suite needed
unless a changed shared contract requires it. No new dependencies.

- [x] Adapter and encoded-stream regressions.
- [x] Bounded opt-in entrypoint and guard tests.
- [x] Review closure, final gates, architecture/backlog/handoff.
- [x] Commit and PR: [#13](https://github.com/floewald/cansim/pull/13).
- [ ] GitHub integration and synchronize main before the next independent outcome.
- [ ] Freshly authorized HIL receive checkpoint, then guarded target checkpoint.

Resume: `cargo test --locked -p cansim-esp32-serial --test duplex_contract` and
`cargo test --locked -p cansim-esp32-serial --example h2-duplex-bench`.
HIL surprises: preserve original evidence, reproduce a falsifiable scenario at
the lowest useful layer, add regression before repair; do not silently retry.
After HIL: S3 shared guarded recording, S4 native migration, L1 long-running
storage, L2 selected load/soak. Early HIL does not replace later acceptance.

## Evidence checkpoint

Three adapter contracts failed against the scaffold; five encoded-stream checks
now pass, including the real codec through the autonomous owner. Two example
guards failed red; four guards now cover arguments, manual-only commands,
input bounds/no retry and uncertain close. The review found that an uncertain
Arm write could leave the enum Disarmed and permit quit; a red-first close
predicate regression reproduced it. Quit and deadline warnings now share a
conservative no-fault/no-pending/Disarmed predicate. Review closure is PASS;
final `cargo xtask check` PASS (142 Markdown files). Desktop/firmware unchanged;
no repeated desktop gate or firmware build. [Early HIL procedure](../../hil/docs/h2-duplex-verification.md)
preserves separate receive and guarded-target acceptance, not yet executed.

Tested code: `5ea3d2a584eac0a0a751b7e7b8c5e3433bc38ed2`; later receipt edits
are Markdown only. `--help` smoke PASS without opening hardware. Final diff
check PASS. PR #13 is ready under the applicable standing merge policy;
inspect actual GitHub state before integration.
