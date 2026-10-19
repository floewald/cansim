# Breadboard rewiring — qualified first capture and grounded repeat

Date: 2026-10-19, Europe/Berlin. Host source HEAD
`761778eb132194da1f3ba0b2df4aecd92353ae8e`. Documentation-only observation;
no root-cause repair, deployment, reset, flash, Arm or motor command.

## Superseding operator correction

After the run, the operator reported that the analyser GND lead had been missed.
The ESP/transceiver shared GND confirmation did not include that lead. Therefore
the planned direct analyser-reference preflight was not satisfied: withdraw
analyser wiring/signal-integrity acceptance. USB may have supplied a reference,
but that return path was not independently verified. Do not discard or rewrite
the original samples or the exact decoded UART matches; qualify their use.
In particular, narrow EN excursions are not reliable reset evidence.

The host's independently decoded Failed DiscoveryReport remains evidence.
Missing analyser GND is not proved to have caused the gateway fault. Power-off
ground attachment/reconnection will also reboot the ESPs; a later successful
run would change more than one variable and would not alone establish cause.

## Scope and original artifacts

Operator reconnected the bench after preparing dedicated breadboard probe
connections, named gateway0001/ECU6 and confirmed shared ESP/transceiver GND.
Operator states the servo has never been connected. Existing isolated Classic
500000-bit/s setup/termination were the intended target, not freshly electrically
measured. Both serial ports were present/unowned before and after; no owner was
killed. Exact running firmware/image identity was not independently verified.

One targeted analyser discovery found `fx2lafw:conn=1.6`, eight D0..D7 inputs.
One 12s/8MHz D0..D5 capture and one five-second receive-only host invocation:
`session-v2-rx-bench --port /dev/cu.usbserial-0001 --isolated-bench
--servo-disconnected --seconds 5 --diagnostics .../host.diag
--record .../receive.csrs`. Capture preceded opening; host exited early in Failed.
Supervisors limited analyser/host to20s/18s; neither limit fired.

Local originals/derived output: `hil/artifacts/rewired-breadboard-Lv4Jrm/`.
Waveform SHA-256: `73daca34edc153f8ead525d05af3897c2527f82c379a1d7baecc8947877e48e0`.
Host diagnostic SHA-256: `bf5e7a6db953965e0982b70906d0db9e7238688ff8d8ec908e4970059de0372b`.
No raw physical capture is promoted into the versioned regression corpus.

## Measured result

Analyser exit0; `.sr` archive contains exactly96000000 one-byte samples,12.000s
at8MHz,23 data chunks. All six channels show transitions. Last operator mapping:

| Printed channel / internal | Gateway signal | Transitions |
| --- | --- | ---: |
| CH1 / D0 | TX0 / GPIO1 | 212 |
| CH2 / D1 | RX0 / GPIO3 | 70 |
| CH3 / D2 | D21 / CTX | 288 |
| CH4 / D3 | D22 / CRX | 6396 |
| CH5 / D4 | D25 / diagnostic progress | 169265 |
| CH6 / D5 | EN | 16 |

Offline non-inverted115200/8N1 decoding with explicit `rx=D0`/`rx=D1` yields
46 gateway bytes and16 host bytes. Both are byte-exact matches for original
host read concatenation / offered-and-accepted Discover write, respectively.
Initial offline attempts used invalid numeric channel names; those outputs are
discarded, not channel evidence. Correct-name decodes succeed independently.

Gateway CRX offline CAN500000 decoding yields120 standard0x101 frames and
24 standard0x102 frames,144 ACK slots labelled ACK,0 NACK and144 end-of-frame
fields. No decoder warnings were emitted. **Installed decoder CRC validation
is a TODO returning true**, so these are decoded fields, not CRC verification
or error-free electrical/physical-bus certification. It also has incomplete
error/overload-frame decoding. GPIO25 markers were not semantically decoded.

EN's16 transitions cover only8 low samples total; first transition is at
7.620619875s, host request starts7.698430375s, gateway reply7.7229875s.
Digital threshold crossings do not prove a reset, valid analogue pulse width,
power stability or causality. No GPIO0 observation exists.

## Host result and disposition

Host exit1. One Discover request1 has a well-formed matching DiscoveryReport:
boot1711725416741154482, epoch0, configuration1, bitrate500000, stateFailed.
No Start or application CAN command was sent. Owner stops with frames0,
Stop unconfirmed, no omitted records/bytes; cause is not reported by this reply.
Original I/O:7 events/62bytes, truncationNone. Source/ports are closed.

The finite recording acknowledged7/7 records and finalized. Independent offline
reopen confirms Finalized structure and the same Failed summary/zero frames.
Structural finalization is not receive acceptance or healthy capture.

Conclusion: analyser acquisition completed and decoded UART matches host I/O,
but the later missing-GND report prevents independent wiring/signal acceptance.
Decoded CAN annotations remain qualified observations. Cansim receive acceptance
FAILED because the gateway explicitly reports Failed. This differs from the
historical silent reply symptom; neither the original incident nor a new cause
is resolved. Good later CAN activity cannot clear a prior latched source fault.
No unchanged retry, reset or flash followed.

Next: attach analyser reference only while both ESPs/analyser are unpowered,
then obtain current preflight before one newly agreed bounded measurement.
Retain the explicit reply for offline source-failure analysis. Do not assume
software or wiring root cause from this run alone.

## Grounded repeat — 2026-10-19

Operator requested one repeat, freshly named gateway0001/ECU6 and explicitly
confirmed analyser GND attached to shared ground. Prior operator statement:
servo never connected. Other isolated500k/probe assumptions were unchanged;
termination/electrical ratings and power-off attachment order were not newly
measured by the agent. Both serial ports were free before/after; no owner killed.

One targeted analyser discovery again found `fx2lafw:conn=1.6`. Capture was
extended to15s so the host run could fit fully after startup. Shell orchestration
waited for first logic data (not a fixed model/tool delay), then launched exactly
one five-second receive-only request using the unchanged binary/flags above.
No reset/flash/Arm/motor command or subsequent retry. Analyser/host supervisors
23s/18s did not fire; analyser exit0, host exit1.

Local evidence: `hil/artifacts/grounded-breadboard-gs2YiJ/`.
Waveform SHA-256: `fd207ad4e896acd8617f71ec1836fed8d03e444546ad34d450779f21134cd3fa`.
Host diagnostic SHA-256: `6b548083f44fd93f2d28dcc3e1eec58ad71e23ce3aec48611a45dbb48aab0ab1`.
Archive metadata:120000000 one-byte samples,8MHz,15.000s,29 chunks,D0..D5.

| Signal | Transitions | Low samples |
| --- | ---: | ---: |
| D0 gateway TX0 | 214 | 22505 |
| D1 gateway RX0 | 70 | 7854 |
| D2 gateway CTX | 360 | 2880 |
| D3 gateway CRX | 7872 | 210616 |
| D4 gateway GPIO25 | 211416 | 107192954 |
| D5 gateway EN | 18 | 614 |

Explicit-name115200/8N1 offline decodes again give46 gateway/16 host UART bytes,
each byte-exact against original host read/write bytes. CRX CAN500k decode gives
150 standard0x101 plus30 standard0x102 frames,180 ACK/0 NACK and180 EOF fields,
empty decoder stderr. The same CRC/error-frame decoder limitations above apply;
EN transitions are not analogue reset proof. GPIO25 was decoded subsequently
in the offline analysis below.

The well-formed matching DiscoveryReport again saysFailed, epoch0/configuration1,
bitrate500000. New boot4130274257241644107 differs from the previous run's boot:
this is not a same-boot ground-only comparison. Cause still unreported. Host
records frames0 and unconfirmed Stop, no omissions; it sends Discover only,
not Start/control. Storage acknowledged7/7 records and finalized; independent
offline reopen preserves exactly that Failed summary, not successful capture.

Conclusion: grounded analyser acquisition, exact UART comparison and CAN field
decoding have useful evidence. The receive session still fails explicitly, so
missing analyser ground is insufficient as the sole explanation. Do not infer
that every electrical connection is certified or that firmware alone is at fault.
Stop hardware attempts; next is offline analysis of the gateway's Failed-state
entry conditions using preserved evidence. Neither a root cause nor incident #86
closure is established. Original captures remain local, with no fixture promotion.

## Offline Failed-entry analysis — no further hardware attempt

Compared the grounded waveform with the current guarded runtime and
[GPIO25 format](../docs/gateway-runtime-progress.md), with an independent
fresh-context source review. Exact deployed image identity remains unverified;
the last documented deployment was normal guarded runtime-marker, not the
intentional Source-fault profile. Source-level narrowing below assumes that
implementation family, not a newly certified binary identity.

Conservative read-only pulse decoding accepted8768 complete marker frames;
ambiguous and trailing incomplete candidates were excluded. Method: concatenate numeric-order `logic-1-N`
chunks, extract D4 at8MHz; require header high33..45us/low33..50us,
ten data highs5..10us or17..23us with intervening lows5..10us,
five LSB-first bits followed by their exact complement, and trailer
high17..23us/low at least33us. Ambiguous/preempted frames remain unknown.
This is source-matched exploratory analysis, not a validated production decoder
or a new regression fixture.

The first complete UART-read-return marker8 begins0.001289750s; fault-return22
begins0.001613625s, followed by step-exit19 and delay-entry20/resumed21.
The recurring sequence is step4, UART-read7/8, fault-return22, step-exit19,
delay20/21. No alert-read5/6, CAN-read13/14, CAN-observe15/16 or dispatch17/18
marker was accepted anywhere in this capture. The first sampled EN transition
is0.152475s and host UART request starts0.229283250s. These are capture-relative
times, not synchronized firmware/host clocks. **Failed therefore precedes the
observed request and EN activity; the original transition into Failed is absent.**
Rejected/partial markers do not prove those operations never occurred.

In `h1_gateway_guarded_v2_espidf.c:48..60`, any single BUS_ERROR, BUS_OFF,
ERR_PASS, RX_QUEUE_FULL, RX_FIFO_OVERRUN or PERIPH_RESET alert, alert-read SDK
error, or contradictory TX terminal alerts invokes Source failure. The check
also runs before a host Start. The first failure remains latched; later good
frames do not clear it. In this implementation a well-formed diagnostic Failed
Discover reply specifically requires Source failure, rather than any generic
Failed reason (`gateway_guarded_runtime_v2.c:35..50`). Startup install/start
failure would not enter the regular service loop.

The Failed loop services read-only UART diagnostics but returns before draining
CAN (`h1_gateway_guarded_v2_espidf.c:154..159`). The NORMAL-mode CAN controller
remains started, explaining why physical ACKs/CRX frames can coexist with zero
host capture frames. A later full receive queue could be a consequence of that
state, not its first cause. PERIPH_RESET is also not proof of ESP/EN reset:
the pinned SDK uses it for a TWAI receive-errata controller reset.

| Hypothesis | Current evidence / limitation | Discriminating next evidence |
| --- | --- | --- |
| Brief wiring/power/ground/termination disturbance after rewiring, followed by latched failure | Leading working hypothesis: operator changed wiring; one unsafe alert suffices; later traffic does not contradict an earlier transient. No original electrical fault was captured. | Freeze the first alert bitmask, SDK result and firmware timestamp, then capture from a controlled cold start with checked wiring. |
| Receive queue/FIFO loss or controller recovery, possibly affected by diagnostic timing | Plausible alternative. RX queue has16 slots; markers add deliberate latency. Low-rate traffic and marker activity alone do not demonstrate overflow. | First-fault data distinguishing BUS_ERROR from queue/FIFO/peripheral alerts; instrumentation timing must remain a declared confounder. |
| Alert-read SDK error / contradictory terminal evidence | Same source-failure path, currently unsupported; no application CAN command in this attempt. | Preserve exact SDK result and first alert snapshot, not later accumulated consequences. |
| Different or intentionally faulted image | Not the last documented deployment; fresh binary identity is unverified. | Verify selected build/profile identity before any future deployment or cause-resolving run. |

No firmware repair, synthetic test addition, new capture, reset, flash or
control followed. The current request's host handshake is not the initiating
event in this waveform. Permanent total UART/CAN disconnection is poorly
supported, but intermittent contact, split breadboard rails, power stability and
termination remain unverified. Do not label rewiring as proven root cause.

Recommended next slice, subject to authorization: retain/expose the **first**
source-fault reason/alert/SDK result before secondary effects, with deterministic
tests preserving the latch and read-only diagnostics. Then agree one cold-start
measurement able to catch that boundary; no blind reset/reflash or guard relaxation.

## Operator-reset repeat — receive/store/reopen PASS

Operator reported resetting the boards and explicitly requested another run.
The same gateway0001/ECU6, isolated500k breadboard/probe setup was selected;
no further wiring change was reported. Earlier confirmation: shared/analyser
GND attached and servo never connected. Continuity, supply quality and
termination were not newly measured; exact deployed image identity remains
unverified. Both serial ports were free before/after; native app remained open
without owning either port. No agent reset, flash, Arm or application CAN command.

One analyser launch used stale USB address1.6, now an ESP USB bridge, and
exited with `No devices found` before logic acquisition or host opening. That
log is retained in `hil/artifacts/post-reset-breadboard-qy5mtZ/`.
Driver-scoped discovery identified the actual analyser at `fx2lafw:conn=1.4`.
One acquisition then ran D0..D5/8MHz/15s, with the same unchanged receive-only
host binary started after first logic data. Host was requested for5s with
original diagnostics and finite recording;23s/18s supervisors did not fire.
Both processes exited0. The operator's reset preceded the capture, so the
reset/startup boundary itself was not measured.

Source HEAD remains`ec94f32dca50d82d6db3b101a6ab9f41c5d8afff` with
documentation-only investigation edits. Host executable SHA-256:
`80c1012f6fd5a7797be1474e3b83a53cdaf1da74c972dfb397330669139c1c8a`.
Local originals/derived analysis: `hil/artifacts/post-reset-breadboard-E87lbs/`.
Waveform SHA-256: `391532dbbc1c4caa38d45d48c7e1febf744db8539a5f7e09f47392a1a71c7e7e`.
Host diagnostic SHA-256: `f138ce43f55e52ec96d2b2cc6910073294fed78481c76cdf166ef8e96d331f9b`.

- Gateway DiscoveryReport: boot6309471237704968616, epoch0, Idle,500000bit/s.
  Correlated Start/Ready establishes epoch1. Host receives61 frames, then
  correlated clean Stopped with next_sequence61. FaultNone, omissions0/0.
- Recording submitted/acknowledged524/524, finalized. Independent offline
  reopen confirms Finalized/524 records, Idle discovery,61 frame observations
  and the clean Stopped receipt. Original I/O retained515 events/5679bytes,
  truncationNone, diagnostic export finished.
- Waveform has120000000 one-byte samples,29 chunks,8MHz,15s. Explicit-name
  UART115200/8N1 decoding gives5567 gateway bytes and112 host bytes, each
  exactly equal to original host read concatenation/accepted write bytes.
  Both UART decoder logs are empty.
- Gateway CRX CAN500k decoding gives150 standard0x101 plus30 standard0x102,
  180 ACK slots labelled ACK and180 EOF fields, empty decoder stderr. The
  existing CRC/error-frame decoder limitations still apply; this is not
  analogue signal-integrity or independent CRC certification.
- The same conservative source-matched GPIO25 analysis accepts15497 complete
  markers, including alert-read, CAN-read,180 CAN-observe enter/return pairs,
  dispatch and scheduler progress; no accepted fault-return22 marker. This
  contrasts with the previous capture's already-Failed loop. Ambiguous/partial
  markers remain unknown. EN has30 sampled transitions/628 low samples; digital
  threshold crossings alone do not certify reset pulses or identify ESD.

Disposition: this bounded CLI receive/store/reopen and paired digital observation
pass after the operator reset. This supports a cleared latched condition and
working observed paths, not a proven wiring or static-discharge cause. No
firmware change occurred; an intermittent electrical fault, startup condition
or software/controller fault remains possible. Do not close incident#86 or
promote originals into Git fixtures. No further hardware attempt followed;
first-fault reporting remains the proposed cause-resolving improvement.
