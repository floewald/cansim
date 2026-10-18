# Gateway GPIO25 stage observation — proposed HIL procedure

Status: separate observer software and bounded startup/request/reply HIL verified
on 2026-10-18; normal guarded firmware subsequently restored and its five-second
CLI receive/store/reopen baseline passed. The original flash-time acquisition
was incomplete; later separately approved captures supplied the positive
evidence. Historical silence/root cause remains unconfirmed. See the
[run receipt](../fixtures/gpio25-observer-2026-10-18.md). This is not standing
authorization to attach probes, reset, flash or capture again.
[Plan](../../docs/plans/gateway-gpio25-stage-marker.md),
[incident evidence](../fixtures/source-fault-hil-2026-10-18.md).

## Separate image and output

The session-v2-source-fault-marker gateway image injects the existing software
Source failure and refuses application CAN enqueue. It additionally configures
only GPIO25 as a diagnostic output. Normal guarded and RAM-only source-fault
images never configure this output. The named profile, generated configuration,
expected macro, board/source/SDK/image manifest and CAN-pin collision guard
must agree. UART0 remains binary 115200/8N1, not a debug console. GPIO setup/
write failure disables marker output, not actual gateway initialization.
The RAM record retains exact SDK errors; pulse codes identify stages only.

Build-only commands after software verification on a clean selected revision:

```sh
hil/firmware/tools/h1ctl v2-source-fault-marker-build --role gateway
hil/firmware/tools/h1ctl v2-guarded-build --role gateway
```

Build does not authorize flash. Verify both manifests/images and console/log
settings before any named deployment; never substitute a normal/fault-only
manifest or use a stale source revision. Marker output adds deliberate delay:
nominal 1750+100*N microseconds per frame (max 3350us), plus GPIO/preemption cost.
No interrupts are disabled, task/heap added or timing equivalence claimed.

## What a complete marker means

Each frame has high500us/low500us header, N short high50us/low50us pulses,
then high250us/low500us trailer. Count only the short pulses between complete
header/trailer; N must be1..16. Preserve raw waveforms and framing ambiguity.
These are nominal software delays, not measured pulse tolerances. Interrupted,
stretched or truncated trains are inconclusive; absence is not a positive
statement about firmware execution. Do not confuse these markers with UART.

| N | Observation at the marker call |
| --- | --- |
| 1 | GPIO observer initialized; guarded startup entered |
| 2 | Runtime initialization/boot identity about to run |
| 3 | UART driver installation about to run |
| 4 | UART parameter configuration about to run |
| 5 | UART0 TX0/GPIO1 and RX0/GPIO3 routing about to run |
| 6 | UART input flush about to run |
| 7 | CAN driver installation about to run |
| 8 | CAN start about to run |
| 9 | Initialization completed; this image still injects Failed, not Ready |
| 10 | Startup call failed; inspect preceding stage and exact RAM error if accessible |
| 11 | First guarded step passed its busy/writing guards |
| 12 | First UART byte read, before parser consumption |
| 13 | First request prepared by the runtime; not yet written |
| 14 | First reply write callback about to call UART |
| 15 | That callback returned the requested local byte count; not physical delivery |
| 16 | That callback returned zero/short; existing uncertain writer stays closed |

Startup codes occur once; progress codes describe only the first corresponding
event, not every request/byte. There is no heartbeat/replay. High GPIO25 after
a truncated marker is not a live state code. The 52-byte RAM diagnostics remain
single-owner/volatile, not atomic concurrent snapshots or host facts.

## Original observer procedure — historical, not standing authorization

1. Freshly confirm gateway0001/ECU6, isolated500k CAN, corrected shared ground/
   termination, no servo/actuators and free serial/analyser ownership. With both
   ESPs powered off, attach analyser CH5/internalD4 to gateway D25, not the ECU;
   keep CH1 TX0,CH2 RX0,CH3 gatewayD21,CH4 gatewayD22 and shared analyser GND.
   Never connect a supply lead, CANH/CANL or USB data pins. Verify input ratings.
2. After software integration, exact build verification and one explicit
   procedure approval, use fresh ignored artifacts. Start a bounded capture
   before the single marker-image gateway flash's deliberate boot/reset.
   Proposed capture:8MHz,240M samples/30s,no trigger,D0..D4. Confirm the tool
   accepts that bound before host open; if unavailable, stop and revise the plan.
   Do not miss startup and then infer its absence.
3. Flash the separately verified marker image once using its named helper,
   then one RX-only discovery/diagnostic recording while acquisition remains
   active. No Arm, motor target, electrical fault injection or ECU flash.
4. Preserve full waveform, host originals, flash/profile identity and timing
   bounds. Match UART RX bytes to host writes, not unrelated clocks. Interpret
   complete GPIO stages alongside TX0/host ingress. Any unexpected outcome
   stops; no reset/retry until green. Restoration is a named separately agreed
   branch of that procedure, not automatic cleanup after unexplained failure.

Useful distinctions: stage+10 narrows startup error;11 without12 despite valid
RX pin bytes points toward UART servicing;12 without13 toward parser/request
handling;13 without14 toward writing admission;14 without15/16 toward the write
call or incomplete observation.15 with TX0 silence still does not prove that
bytes left the pin. Missing markers also allow GPIO contact/setup/capture errors.
No result alone proves historical cause or excludes electrical trouble.

Any future observer procedure needs its own approved deployment and physical
preflight. The currently restored normal guarded image does not emit these
GPIO codes; do not interpret an idle marker lead as a normal-image fault.
