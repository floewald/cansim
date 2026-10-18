# GPIO25 stage-marker test image — preparation only

Base synchronized 7563496 (PR #83); branch codex/gateway-gpio25-stage-marker.
Operator confirmed gateway D25/GPIO25 unused and accessible on 2026-10-18.
This permits software preparation, not connection, flash or another capture.
Keep the installed 74a60ab test image and existing probes untouched.

## Bounded outcome

Separate session-v2-source-fault-marker profile, defaults, expected macro,
build directory and manifest. It retains the source-fault injection and both
unconditional enqueue refusals. Reject ordinary/mixed configurations, wrong
role or CAN pins overlapping fixed marker GPIO25. No normal/fault-only image
drives GPIO25. UART0 and session grammar stay unchanged; no recovery or new CAN
API. The existing RAM diagnostics remain the exact SDK-error record.

Emit framed pulse-count codes on GPIO25 from the sole owner: startup entry,
attempted stage, startup failure/complete, first loop, first RX byte, first
prepared request and first UART write attempt/result. No periodic heartbeat,
per-byte stream, callbacks, dynamic allocation or new task. GPIO setup failure
disables observation, not gateway startup. GPIO write failure disables later
markers and retains its error; never invent a completed frame.

Frame: high500us/low500us header; N high50us/low50us pulses; high250us/low500us
trailer. Valid N=1..16. Require complete framed capture; counts alone or absent/
malformed markers are inconclusive. Nominal inserted delay <=3350us per frame,
plus GPIO call/interrupt/scheduling time; no interrupts disabled or timing/load
equivalence claimed. Observer perturbation cannot establish historical cause.

## Evidence matrix

| Claim | Evidence | Near miss / non-claim |
| --- | --- | --- |
| Fixed pin and bounded framing | Actual marker C with fake GPIO/time, every code, exact level/delay sequence and initialization failure | Invalid codes emit nothing; interrupted output disables later markers |
| Producer stages agree with GPIO observation | Real UART/TWAI/startup composition with marker implementation, decode fake pulse counts before SDK calls and writes | Same tests without observer; no assertion of real pulse widths/contact |
| Image isolation | Actual profile guard negative matrix and helper manifest/tamper checks | Normal/fault-only binaries never select marker source or app init |
| Authority unchanged | Existing source-fault/guarded and C/Rust composition tests | No Arm or physical effect; normal controller ACK remains possible |
| Ready software | One targeted review, firmware host gate, one final workspace gate, actual ESP marker and normal builds | No flash/HIL or original fault repair |

Use TDD, then one independent review of GPIO isolation, finite work and unchanged
authority. Stop after software preparation at probe/flash gate. Next physical
proposal: with power off, CH5/D4 to verified gateway D25, shared analyser GND
unchanged; fresh preflight and one named flash/capture/restoration procedure.
Do not ask operator to attach now or infer permission from free-pin confirmation.

## Software verification checkpoint

TDD RED: the profile guard originally accepted marker configuration without
its expected test-profile macro (/tmp/cansim-gpio25-profile-red.log). The new
producer target initially could not configure without its implementation
(/tmp/cansim-gpio25-marker-red.log). These prove missing observer/profile
behavior, not reproduction or repair of the historical live UART silence.

GREEN: firmware host gate 26/26 CTest checks plus helper manifest/tamper and
static defaults contracts PASS. Real startup/UART/TWAI composition observes
complete pulse codes before the corresponding SDK calls and first write;
successful and failed startup, GPIO configuration failure, accepted/short
writes, malformed requests, saturation and idle progress remain distinct.
The same composition also passes without the observer. Existing real-C/Rust
Failed-report and original silence replay 2/2 PASS. One targeted independent
review of profile isolation, finite failure handling and unchanged authority
PASS with no actionable findings. No hardware action occurred.

Final workspace gate PASS: 630 Rust tests, format/lint and 231 Markdown files.
Final focused marker/startup/profile checks 4/4 PASS after include/doc cleanup.
Logs: /tmp/cansim-gpio25-host-gate.log, final-focused.log, composition.log,
final-gate.log; source-bound ESP builds follow before delivery. Only complete
measured marker frames can later support HIL stage claims. User-confirmed free
GPIO25 does not establish electrical contact or approve deploying the image.
