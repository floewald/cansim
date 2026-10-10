# Startup evidence readiness and investigation return point

Base: `f7a968e2931c5b2a6ff62efc3be919b06418bffb`;
branch: `codex/startup-evidence-harness`.

## Bounded outcome

Update the harness first, distinguishing diagnostic repair from historical
root-cause resolution. Record the failed early HIL checkpoint and the smallest
next investigation. This is a documentation/workflow slice: no parser/firmware
repair, new framework, serial open, fault clear or CAN command.

Acceptance checks:

1. Recurring transport investigations require bounded rejecting-boundary
   evidence; absence blocks root-cause claims, not unrelated software delivery.
2. Rules preserve one reader, bounded resources, authority and original versus
   synthetic provenance. No new default full-suite gate or blanket review.
3. Handoff records PR #13 as integrated and early clean HIL acceptance as failed;
   long-term recording/native goals remain open, not replaced by diagnostics.
4. Markdown link/whitespace and diff checks pass. No hardware proof is claimed.

## Observed incident, not a reconstructed byte capture

At clean main `f7a968e`, the authorized 30-second receive-only background run
displayed real status and heartbeat after capability, but latched malformed
COBS and four pre-capability event facts. No Arm/target was attempted. The
local run record is `target/cansim/h2-duplex-2026-10-10-rx-01.md`; the original
typed log is beside it. Neither includes rejected original UART bytes or
write-boundary evidence. No original hardware fixture is promoted by this plan.

Earlier diagnostic classification and H2 ordered-tail repairs remain valid;
this observation does not prove their regression or a CAN electrical failure.
Existing synthetic damaged-envelope/tail and worker-lockout checks passed.
They test containment, not the unknown startup cause.

## Analysis and next implementation order

1. Inspect the stream decoder, host handshake and firmware request handling.
   Compare host connection lifetime with a gateway that keeps the same boot.
2. Reuse encoded transport tests for clean attachment versus acquisition inside
   a packet, before-capability traffic, fragmented reply and post-capability
   damage. Assert order, correlation, state and fault/authority; do not equate
   an expected rejection with a demonstrated implementation defect.
3. Deliver opt-in bounded ingress/request diagnostics on a separate branch:
   original bytes/read boundaries, host times, partial-write/flush outcomes,
   and explicit truncation. No second reader, hidden recovery or new authority.
4. After fresh preflight/authorization, capture one named diagnostic attempt.
   Preserve failure, minimize exact captured input and add a regression before
   selecting a repair. If evidence does not discriminate, keep cause unknown.
5. Verify a demonstrated repair with focused tests/review, then a separately
   authorized HIL run. TX additionally needs exact H2 firmware-profile identity;
   the last restoration record names the normal receive-only gateway profile.
6. Return to shared guarded recording/native migration, long storage and soak.

| Hypothesis | Supporting evidence | Still missing |
| --- | --- | --- |
| Host starts inside an already-running packet | Stable previously observed boot and startup-only framing symptom | Rejected bytes/read boundaries at attachment |
| UART envelope malformed for another reason | COBS decoder error with later valid facts | Original bytes, their source and corruption mechanism |
| Initial capability write/reply lost or delayed | Capability observed after roughly the retry interval | Host write outcomes and matching device reply evidence |
| CAN fault or ECU crash | Not demonstrated by this serial diagnostic | Actual controller/electrical/reset evidence |

## Checkpoint

- [x] Harness/diagnostic rule and reusable lesson written.
- [x] Current handoff and immediate backlog priority corrected.
- [x] Documentation validation: `cargo xtask docs` PASS (143 Markdown files),
  `git diff --check` PASS. Self-check of all four acceptance items PASS.
- [x] Integrated [PR #14](https://github.com/floewald/cansim/pull/14) at `90db477`;
  local main synchronized with identical verified content.
- [x] Candidate startup scenarios: [attachment tests](startup-attachment-regressions.md).
- [x] [Bounded ingress/request diagnostics](bounded-serial-diagnostics.md)
  implementation; original-byte HIL capture remains separately pending.
- [ ] Original-byte capture, demonstrated repair and HIL acceptance.

Resume at this plan and actual Git state, not a broad reimplementation. The
first pending implementation is evidence collection, not fault suppression.

Initial source inspection: the host decoder treats the first acquired byte as
an encoded-packet start and validates at the next delimiter. It has no proof of
alignment when attaching to an already-running gateway. A suffix of a valid
packet can therefore be rejected while later complete packets remain valid.
The adapter latches that error; a later capability does not clear it. This
establishes a plausible software scenario, not the mechanism of the physical
incident. The gateway polls incoming UART bytes while publishing observations;
an observed retry-interval reply alone does not prove the first request was lost.
