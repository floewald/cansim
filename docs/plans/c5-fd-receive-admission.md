# C5 FD receive admission

Next authorized shared-transport prerequisite, after PR149. Pure deterministic
admission only: no UART, controller, timer, queue, retention store, app service,
recording, UI/MCP activation or hardware action. Both the decoded packet and
supplied independent host time remain in each returned record; original serial
bytes and rejected framing input remain caller-owned.

## Acceptance

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Exact selected FD profile and Ready identity establish scope | C-produced Ready + FD frame through real stream decoder at every split | Wrong request/proposal/profile, MAX floor | Live boot identity |
| Bootstrap never advances current horizon | Pre-Ready frames/errors and delayed Ready tests | Foreign after Ready | Bounded retention |
| Identity/config/sequence/device clock fence | Typed near-miss matrix, max counter | Gap, duplicate, backward time | Physical clock quality |
| First fault cannot be cleared by a healthy tail | Framing/source/profile failure tests | Replayed Ready/clean frame | Fault recovery policy |
| Stop confirms only correlated drain boundary | Exact request/identity/horizon/time tests | Wrong receipt, late data, duplicate receipt | Actuator stop/recording finalization |

A valid scoped evidence item consumes one sequence before a body-level source
loss/fault/profile inconsistency latches a fault; the returned item retains its
concern. Invalid metadata/envelope/body cannot advance the horizon. Admission
never fabricates current facts from bootstrap packets.

After Ready, Report must match boot/configuration/epoch/full profile. Capturing
requires Capturing state. During pending Stop, Capturing or Stopping is allowed,
but neither report confirms closure. No report becomes another Ready.
Stopped is the sole exact close receipt. A faulted receipt remains faulted even
if Stopped confirms its reported boundary. Post-close traffic cannot reopen it.

Deep-lane plan review: Terra PASS. Check first/last sequence representability,
immutable Ready across Stop, duplicate Stopped and profile fault consumption.
Focused Rust tests plus one final core gate, bounded review of actual diff.

AI/API impact: no product capability change. Future desktop and MCP share this
application-owned admission outcome; no alternative AI decoder or hidden retry.
Remaining named gap: bounded C5 runtime, recording and public adapter/operations.

## Verified checkpoint — 2026-11-14

Red-first contract failed on the absent admission API. Eleven focused Rust
contracts pass, including actual portable-C codec fixtures through the v3 stream
decoder at every split, source/profile concerns, first-fault retention and exact
Stop boundaries. Strict all-target physical clippy and `cargo xtask check` pass.
Bounded Terra source/test review: PASS, no actionable findings; reviewer did not
independently rerun gates. Existing portable-C producers are unchanged from the
35-test session-grammar gate in PR149; no duplicate C build or HIL was needed.

No serial port, firmware or hardware state was changed. The capability map and
backlog now distinguish the measured C5 reference exchange from these software
foundations and the still-pending product provider. The original Classic issue
is not diagnosed or repaired by this slice.

Next product-workflow decision is pending: periodic ECU telemetry/recording
first, or fixed request/reply with an explicit Send action. This changes the
product firmware traffic-generation profile and transmit-control work. Proceed
with that selected vertical workflow and its bounded shared application owner;
do not silently enable periodic physical transmission from this handoff.
