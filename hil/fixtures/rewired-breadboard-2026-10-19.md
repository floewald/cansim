# Breadboard rewiring — acquisition complete, analyser ground missing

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
