# Diagnostic analysis workflow

Use this for unexpected behavior, HIL failures and misleading diagnostics.
It complements the [harness](harness.md) and [HIL rules](workflows-and-rules.md);
it does not add a mandatory review or a separate testing framework.

## The evidence-led loop

1. **Preserve and bound the symptom.** Record revision, source/role, selected
   configuration, expected/observed behavior, minimal steps, timestamps and
   original artifacts. Separate observation from interpretation: a rejected
   host packet is not automatically a CAN wire error or an ECU crash. Keep
   private/proprietary input out of committed fixtures.
2. **Locate the boundary.** Distinguish electrical/controller, serial framing,
   protocol session, application projection, recording and UI. Check whether
   the current diagnostic actually distinguishes these layers. Preserve
   identity, correlation, clock provenance and loss evidence; never invent
   unknown details. Add bounded observability before a speculative repair.
3. **List a few falsifiable hypotheses.** Use a small fault tree when there
   are competing causes. Mark branches proven, ruled out or unknown. For each
   plausible cause, state the supporting/contradicting evidence and smallest
   safe experiment that distinguishes it. This is a concise reasoning record,
   not a transcript of private internal thinking or a buzzword checklist.
4. **Reproduce at the lowest useful layer.** Write a deterministic failing
   test with fixed inputs/time/order. Preserve original captures separately
   from minimized or fault-injected data. A recording-reopen test proves
   evidence retention, not serial delivery; a synthetic parser test proves
   that scenario, not the cause of an old HIL incident. Include the closest
   valid case and invalid near miss.
5. **Repair the demonstrated defect.** Keep guards, authority and raw evidence
   intact. Do not turn missing capability into readiness, suppress warnings
   because later frames look healthy, or reset/retry until failures disappear.
   If the cause is unknown, label the change diagnostics or mitigation.
6. **Verify and close honestly.** Run focused regressions first, then the
   relevant final gate and existing risk-based review. Hardware-dependent
   claims need a separately recorded HIL repeat. Record changed behavior,
   residual uncertainty, next discriminating check and a reusable lesson.

## Small incident record

Keep this in the slice plan or HIL run record; no new tracking system is needed:

- Symptom, expected behavior, scope and exact source artifacts.
- Fault boundary and compact hypothesis/evidence/experiment table.
- Deterministic reproducer, original versus derived input, and near miss.
- Repair or mitigation; acceptance evidence and explicit non-claims.
- Unresolved items, owner/next step and interruption handoff.

## Transport evidence readiness

Before the next diagnostic attempt at a recurring startup/framing/handshake
fault, name the question and check that the capture can answer it:

- Preserve bounded original received bytes with read boundaries and monotonic
  host timestamps; keep parser rejection and decoded facts separate.
- For handshake questions, retain ordered request identity/bytes, successful
  partial-write progress, write/flush errors and uncertainty, plus retry times.
  A host write or flush is not proof of device receipt or response.
- Declare byte/event/time limits and visible truncation or capture failure.
  Observation must not add a second reader, unbounded queue or hidden retry;
  diagnostics failure must not silently change authority or claim completeness.
- Label original hardware input, minimized input and synthetic scenarios
  separately under the [corpus policy](trace-corpus-policy.md). Do not commit
  original bench bytes without approval or infer missing bytes from decoded rows.
- Exercise the existing byte-stream tests at relevant attachment offsets:
  clean packet boundary, partial encoded packet, delimiter and split reply.
  Add valid near misses and post-handshake damage. Host reconnect and device
  reboot are different scenarios; deterministic timing is not UART timing proof.

If these data are unavailable, mark root-cause acceptance blocked. A separately
authorized behavior-only HIL check may still be useful, but must not be called
a root-cause experiment. Never reconnect/reset until a preferred pass appears.

In closure and handoff, distinguish diagnostics repaired, fault handling
verified, and root cause resolved. A root-cause claim needs a discriminating
reproducer and evidence supporting that mechanism in the original incident;
recovery from synthetic damage proves only that tested scenario. Hardware
acceptance after a repair still requires a separately recorded, authorized run.

Stop when the named acceptance checks pass or the next useful experiment needs
new authority/evidence. Do not broaden the investigation to unrelated UI or
architecture work. An unexpected physical controller/authority/wiring fault
still means stop and preserve evidence under the existing safety rules.
