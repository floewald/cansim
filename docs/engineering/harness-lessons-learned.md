# Harness lessons learned

This is a compact, non-confidential log of reusable engineering lessons. It
does not replace a slice's plan, evidence matrix, or final handoff. Add an
entry only when an observed failure or review finding changes a general check;
do not turn every implementation detail into process.

The harness can increasingly automate checks for known invariants. It cannot
autonomously decide product scope, accept a safety model, or authorize physical
bus transmission; those remain explicit human decisions.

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
