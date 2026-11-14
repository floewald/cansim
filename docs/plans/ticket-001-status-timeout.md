# LOCAL-001 — Receiver keeps stale status healthy after telemetry stops

Status: owned synthetic ticket and acceptance specification, not an observed
product defect or an implemented/passing regression. No Jira account required.
This does not reproduce or explain the intermittent physical gateway incident.

## Ticket behavior and failure condition

A virtual receiver monitors `ServoStatus` on `VirtualCAN` using the owned
[servo ARXML](../../examples/arxml/virtual-servo.arxml). The matching identity is
standard Classic data frame `0x101`, eight payload bytes, on that selected bus.
The source emits valid status every 100 ms. The receiver must mark status stale
when 300 ms have elapsed since its last matching valid observation, unless a
new matching observation arrives at exactly that deadline. A missing response
must not overwrite the last value with zero; value and freshness are separate.

The deliberately faulty test model uses a 400 ms timeout. This models the ticket
symptom: status remains healthy beyond the required 300 ms interval. Retain that
model only as an explicit test fixture, never as a production-default defect.

## Reproduction and regression cases

Use virtual session time and a finite 700 ms run. Nominal status frames occur at
0, 100 and 200 ms. Suppress further delivery to this receiver for the missing
status case; keep source emissions, suppressed deliveries and actual receiver
observations distinguishable in evidence. Record the fault's layer and interval.
No wall-clock sleeps or physical transmission are needed.

| Case | Expected result |
| --- | --- |
| Faulty 400 ms model, delivery stops after 200 ms | Healthy at 500 ms violates the ticket; behavior assertion FAIL, symptom reproduced. |
| Correct 300 ms model, same input | Healthy just before 500 ms; stale at 500 ms; behavior assertion PASS. |
| Valid status arrives at exactly 500 ms | Process observation before freshness evaluation; healthy at 500 ms, next deadline 800 ms. |
| Extended `0x101`, wrong bus/form or wrong payload length at 500 ms | Does not refresh this receiver; retain/reject the original frame explicitly. |
| Evidence has a gap covering the deadline | INCONCLUSIVE, not proof of silence, passing behavior or reproduced failure. |

The test suite passes when it correctly identifies both the intentionally failing
model and the passing model. Do not equate a passing test harness with a passing
ticket assertion. The exact-deadline rule is this ticket's requirement, not an
implicit change to every existing scheduler or model.

## Required deliverable

One saved local ticket/scenario, validated definition binding, explicit model
version and fault, structured run verdict and original-evidence report. Retain
definition digest, scenario/build identities, clock, raw sequence references,
freshness transitions, observation coverage and recording health. UI and MCP
must operate the same application owner and expose equivalent results.

Implementation should use failing tests first at the behavior boundary, then
one actual scenario-to-report composition test including the evidence-gap case.
Existing virtual scheduling and ARXML code are the starting point; the generic
fault/scenario runner and freshness model are still to be implemented.
