# Virtual multi-ECU servo tracer

Branch `codex/virtual-multiecu-servo`, based on synchronized main `ac1a985`
(PR126). The agreed software batch continues with executable multi-ECU CAN.

## Outcome and boundaries

Demonstrate two independently controlled instances of the existing
`motor-target-v1` behavior on two explicitly bound virtual CAN networks. A
single session owns virtual time and raw evidence; each ECU receives commands
through its own bus mailbox, runs the existing strictly-future 10 ms input,
plant and publication rules, and publishes real fixture status. The same CAN
IDs on the different networks must not cause cross-network effects. A finite,
isolated example is not the active servo workspace or an editable project
runtime; label it accordingly. Do not save it in the single-motor recording
format, which does not describe these bindings.

Topology, ECU behavior and imported message definitions remain distinct. Bind
controller and motor ports explicitly to a validated, copied project snapshot;
reject missing, ambiguous, repeated or cross-network bindings, and more than
one fixture motor per bus (its fixed command ID has no address distinction).
Include the full frozen configuration or its content identity with results;
the authored revision alone is not a content identity. Bound input and output
sizes and virtual duration. No physical access, LIN, CAN FD behavior, wire
timing, generic behavior registry or arbitrary transmission is implied.

## Verification and AI/API impact

Deep lane. Add failing behavior tests first, including both network isolation
and a timing near miss, before implementation. Reuse the current fixture's
behavior rather than maintaining a competing timing model; existing one-motor,
cyclic and managed-recording contracts must continue to pass. Check raw
observation provenance and one fact per emission even with several receivers,
frozen input, invalid bindings, bounds and deterministic time. Provide a
discoverable structured, permission-checked API and an appropriately labeled
desktop route to the same application result. Test denied/revoked access and
ensure this isolated operation cannot change the active workspace. Document any
remaining AI/UI coverage gap instead of implying parity that does not exist.
Review the resulting change independently for timing, identity, isolation and
authority; run focused tests and the applicable final core/native/frontend
gates with the Python virtual environment. Record actual evidence below.

## Checkpoint

The fixture now exposes an explicit behavior attached to a caller-owned session;
the existing scenario delegates to it, retaining the cyclic and managed emission
paths. Application tests were red before composition existed and now exercise
two separate networks, swapped targets, one observation per emission with an
extra receiver, frozen bindings and invalid/cross-network/same-bus bindings.
The bounded example is available to the desktop and through the same structured
application result in MCP. An attached bridge test checks read-only denial,
equivalence to the application result, unchanged owner and revoked access.
The named independent review of timing, isolation, identity and authority is
complete; final gate evidence is recorded below.

The independent review found that raw IDs and bytes were returned without the
fixture-profile identity needed to interpret them. The application regression
was red before adding `motor-target-v1` and its fixed 100 ms status period to
the report and shared projection. The desktop shows both, the API regression
checks them, and the reviewer confirmed closure. The report also retains each
raw frame's identifier format and frame form. A producer-generated report
fixture is checked against the real native result and consumed by the desktop
component test, rather than maintained as an unrelated handwritten DTO.

| Boundary / acceptance | Focused evidence and near miss | Still unproven |
| --- | --- | --- |
| Fixture → one shared scheduler | `shared_motor_behavior`: multiple buses, same-tick input order, foreign wake-up and nonempty-mailbox refusal; existing cyclic/managed recording tests | Physical timing or mixed protocols |
| Validated topology → behavior composition | `virtual_motor_project_contract`: swapped targets, raw observation source, frozen setup, wrong/missing/reused ports and duplicate fixture network | General project lifecycle, persistence and arbitrary model loading |
| Application → desktop/API | Native and component demo tests plus `isolated_motor_demo_requires_permission_matches_application_and_respects_revocation`; invalid target, denied/revoked grant, unchanged owner | Real user validation and recording support |

The macOS native review app showed target 600/0 and position 10/0, then the
reverse target and position; both raw status rows remained on their respective
networks. The application was left open with the original virtual example.
Frontend install/build/aggregate and native tests/strict lint passed at
`f06a1c1`: receipts `target/cansim/validation/1793314028147872000-21749-0/receipt.tsv`
and `target/cansim/validation/1793314028147872000-21748-0/receipt.tsv`.
They do not prove physical behavior, other platforms or user acceptance.

The first core gate failed at two existing synthetic-audit tests with
`AlreadyExists` when creating process-ID-only temp directories. The complete
failure is retained in
`target/cansim/validation/1793314028147869000-21750-0/core.log`. A reused PID
and leftovers are plausible, but the failure did not record when those paths
were created. A red-first test now pre-creates a candidate with a marker and
requires the allocator to create a different directory without touching it.
The two tests use this bounded atomic allocation instead; their full 11-test
group passes. This changes test infrastructure only, not runtime behavior;
the independent reviewer passed the repair. The next core gate passed both
audit tests, then failed its modern MCP catalogue test because the added demo
tool increased the expected count from 15 to 16. The failed receipt is
`target/cansim/validation/1793314309033053000-26016-0/receipt.tsv`. The test
now checks the new tool is discoverable and successfully executes it through
modern metadata without changing the shared owner; its focused group passes.
The complete automation suite passed after the correction. The final core gate
passed at `011bb34`, receipt
`target/cansim/validation/1793314498112742000-26588-0/receipt.tsv`. Native and
frontend receipts at `f06a1c1` remain applicable: the intervening changes are
test-only and documentation, with no changes to their source or inputs.

AI/API impact: **covered for this bounded intent**. Both surfaces use the same
application run and report projection. The API exposes two targets and full
returned configuration/evidence, with explicit virtual-control permission; no
shared-owner or recording claim. Arbitrary editable projects and behavior
bindings have application-level composition only and are not yet exposed as a
desktop/API authoring workflow; track that gap under M4 in the backlog.
