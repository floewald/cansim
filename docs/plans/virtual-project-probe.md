# Virtual multi-network project probe

Branch `codex/virtual-project-probe`, based on synchronized main `e61e3c0`
(PR115 merged). The user approved a broad multi-ECU/multi-protocol direction and
wants a representative first tracer; this slice is virtual CAN only.

## Outcome

Compose a fresh isolated virtual session from the validated project definition.
A bounded deterministic probe emits one known Classic frame on each network
with at least one connected port, plus one FD frame on networks whose project
configuration explicitly allows FD. The first connected port is the named
virtual source; all other ports on that same network receive the frame. Evidence
retains project ID/revision, named network/source, frame form and original journal
sequence/virtual time, with per-port delivery counts. This is an isolated probe,
not ECU behavior, a shared desktop run, a recording, hardware capability, wire
arbitration or LIN implementation.

| Acceptance | Evidence / near miss |
| --- | --- |
| Compose validated snapshot | Change the caller's draft after Start; the composed session uses the original topology and identity. Invalid or dangling connections fail validation before a session exists. Source selection is fixed by the probe, not caller input. |
| Two networks and multiple participants | Real parser→application→`VirtualCanSession`: one observation per emission with two receivers; no cross-network delivery, exact raw identity and deterministic ordering; exercise Classic and FD only on enabled networks. |
| Bounded and passive | ≤16 networks, ≤64 ports and ≤32 probe emissions, fixed frame identities, no port/file/hardware access, no automatic real-time pacing. Empty networks are explicitly reported, not fabricated as active. |
| AI/API impact | Same application probe callable through a structured MCP tool with explicit virtual-control permission; report its isolated owner and result. Shared desktop session remains untouched; input shape/example and limits discoverable. Invalid input and read-only/revoked access refuse. UI integration remains a named follow-up, not claimed. |

The existing motor workspace and its recording behavior remain unchanged. No
LIN schema/runtime, arbitrary sender, model loader or physical authority is
added. Deep lane: red-first application and consumer tests, one risk review of
isolation/identity/permission, then core and native gates with Python venv.

## Focused evidence

The application test first failed because the probe did not exist, then passed
for an actual two-network session. Classic and FD observations retain journal
sequences 3/7/11 and virtual times 1/2/3 ms; two CAN-A receivers each receive
one frame without duplicating the observation, while the CAN-B source does not
receive CAN-A traffic or its own frames. An edited draft does not alter the
already-created probe. An empty network reports no observation. A separate test
uses two ports on one participant and verifies Classic and FD arrive only at
its CAN-B port.

A read-only MCP client cannot invoke the probe. An attached authorized client
gets the same observation identities and payloads as the real application
probe, without changing the existing desktop owner; access after revocation is
refused. A maximum 16-network/64-port project produces 32 observations and a
bounded reply that fits the private bridge. The named independent review
passed network isolation, per-port identity, FD gating, evidence, frozen input,
permission and isolated ownership. The multi-port and FD receiver regressions
were added after that review. No live UI, physical device, LIN or ECU model was
used.

Final software gates passed with the Python virtual environment: core
`target/cansim/validation/1793297498827491000-51674-0/receipt.tsv`, and native
tests/strict lint `target/cansim/validation/1793297426013425000-51336-0/receipt.tsv`.
The checked example has a listener on CAN B as well as two CAN A receivers.
