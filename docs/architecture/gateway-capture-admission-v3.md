# Wire3 receive admission

Status: pure deterministic host-side admission, built on the
[wire3 envelope/evidence](gateway-packet-v3.md) and
[session-control grammar](gateway-session-payload-v3.md). No UART, controller,
timeouts, retry, original-byte store, bounded retention, recording or product
connection is implemented here. The [slice plan](../plans/c5-fd-receive-admission.md)
records evidence and remaining integration.

## A1: explicit selected scope

Construction validates a nonzero Start request ID, proposal nonce and the entire
selected capability profile. No discovery or serial access occurs. State starts
AwaitingReady. Only Ready with the exact request/proposal/profile and a
representable next sequence (not MAX) establishes Capturing and the initial
sequence floor/device-time boundary. Configuration is taken from that admitted
Ready; no pre-Ready event can supply it.

Valid pre-Ready traffic remains Bootstrap; malformed ingress is returned with
its bootstrap flag. Neither seeds the horizon. A wrong Ready remains bootstrap
with a concern; the enclosing owner must enforce its request deadline. Only an
exact correlated Start refusal latches StartRefused. Missing or unrelated
replies are not success. This component does not prove Start was dispatched:
the future I/O owner must preserve the pre-dispatch partial-packet boundary.

## A2: current evidence and first fault

After Ready, identity (boot/epoch/nonce), configuration, sequence and device
clock must match the current scope. Sequence must equal expected next; clocks
may be equal but cannot regress. Increment uses checked arithmetic. Invalid
metadata, malformed payload or envelope failure cannot advance the horizon.

A valid scoped evidence item advances the horizon before classifying a source
concern: loss, Faulted health, BusOff controller, changed capability profile or
FD frame under a Classic-only selected profile. The record retains the exact
value and concern. That consumed event is not a clean current-status update.
Degraded health/ErrorPassive remain reported evidence, not automatic recovery
or automatic failure. These rules do not revise legacy CAN fault policy.

Every fault latches the first reason. Healthy-looking tails and duplicate Ready
cannot clear it or advance the horizon. The caller must retain returned decoded
packets and independent host receipt times; they are not original serial bytes.
Rejected framing results remain separate because no packet/device identity can
be invented for them. This component has no bounded raw storage of its own.

## A3: control replies cannot rewrite current scope

An exact Ready duplicate while Capturing or Stopping is a no-op receipt: no new
scope, sequence floor or Stop change. Changed/late Ready after closure faults.
A post-Ready passive Report must match boot/configuration/epoch/full capability
profile. Capturing accepts only reported Capturing; pending Stop also accepts
reported Stopping. Neither confirms closure or becomes a new Ready.

Stop preparation requires admitted Ready, a nonzero request ID and no prior
Stop/Stopped. It returns a packet; it performs no write or retry. It is allowed
on a faulted admitted attempt, but cannot clear the first fault.

Stopped must match the pending request, full identity, exact expected-next
horizon and nonregressing device time. Exact duplicates are accepted as the
same reported boundary; changed duplicates fault. After a prior fault, even a
matching Stopped is explicitly unclean and state remains Failed. It confirms
only the correlated reported boundary, never lossless capture, actuator stop,
physical bus silence or recording finalization. Later data cannot reopen it.

## Evidence and pending integration

The C-produced Report/Ready/full-FD-frame fixtures pass through the actual v3
stream decoder/admission at every split. Focused tests cover bootstrap gaps,
foreign identity/configuration, sequence order/exhaustion, clocks, profiles,
source concerns, malformed ingress, refusals and Stop/retry/duplicate boundaries.
No new C runtime or physical capture is implied. The next layer must enforce
exclusive ownership, bounded ingress/retention, dispatch and deadlines before
publishing these outcomes through the shared application to desktop and MCP.
