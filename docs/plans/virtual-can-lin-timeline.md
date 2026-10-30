# One virtual timeline for CAN and LIN

Branch `codex/virtual-can-lin-timeline` from synchronized main `44a9694`
(PR137). This bounded software example continues the user's agreed order.

## Outcome and architectural boundary

Run the existing `motor-target-v1` Classic CAN behavior and existing LIN
unconditional schedule on one actual deterministic virtual scheduler for
50 ms. Command the motor once at time zero; drive both behaviors from the
same scheduler, with a 10 ms motor status period and five LIN slots. Preserve
standalone LIN's behavior/API by extracting reusable clock-free LIN-owned slot
logic. The application temporarily coordinates via the scheduler already owned
by `VirtualCanSession`; this is a concrete transitional seam, not a claim that
a final protocol-neutral session/project architecture exists. LIN must not
import CAN frame or session types. The application dispatches opaque wake-ups
to their protocol behavior and fails on foreign/incorrect work.

Collect original CAN journal observations and typed LIN header/response events
when they occur; preserve each protocol's local sequence and identity. Add a
separate report order and shared virtual instant so equal-time dispatch is
explicit, not a new canonical mixed journal. Register the motor before LIN and
exercise/document equal-time phase and registration order based on the actual
scheduler. Show profile, network, source and complete original facts in both
desktop and permission-checked MCP. This is an isolated, finite, unrecorded
example: no automatic forwarding, LDF/ARXML integration, physical timing,
hardware, general mixed project, synchronized physical clocks or ECU behavior
beyond the named fixtures is implied.

## Verification and AI/API impact

Deep lane, TDD. Preserve existing standalone LIN and motor tests; exercise
clock-free slot due/duplicate/foreign work refusal, single versus partitioned
advance, explicit same-instant event ordering, CAN raw frames and source,
LIN ID/parity/header-response link/checksum, no duplicates/skipped work and
stable repetition. A real attached bridge must check shared app result, denied
and revoked virtual-control permission and unchanged active owner; desktop
producer-backed fixture and component test must present both protocols and
limits. Bound all events and outputs. Independent review names timing, protocol
separation, ordering, source identity and authority, then core/native/frontend
gates run with the Python virtual environment. Native visual and physical
checks remain separate. AI/API impact: covered for this bounded example only.

## Implementation checkpoint

Red-first LIN tests cover clock-free dispatch at exactly the next slot,
wrong/duplicate/skipped/exhausted refusal and equality with the unchanged
standalone session, including a nondefault payload. The application uses the
actual CAN session scheduler and captures typed events immediately on dispatch;
its red-first tests cover single versus partitioned time advance, repeatability,
foreign wake-ups, source identities, exact command/status bytes, LIN links and
same-time phase/registration order. The 50 ms report has 16 ordered events:
one CAN command, five CAN statuses and five LIN header/response pairs.

The desktop's producer-generated fixture and frontend tests display the same
report with separate local sequences and an explicit report order. Real
bridge/MCP tests cover shared output, virtual-control denial and revocation,
unchanged active owner and bounded result. Focused application, automation,
LIN, native and frontend checks passed; independent review passed timing,
protocol separation, provenance, bounds, authority and UI/API parity. Full
software gates remain to be recorded. This is not a general mixed project,
forwarding rule, recording, physical timing or native visual acceptance.

Final core, native and frontend gates passed on clean code commit `c02d8b8`
with the Python virtual environment on PATH. Local receipts:
`target/cansim/validation/1793395799944590000-24076-0/receipt.tsv`,
`target/cansim/validation/1793395800903930000-24203-0/receipt.tsv`, and
`target/cansim/validation/1793395826786682000-24316-0/receipt.tsv`.
