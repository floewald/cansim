# GPIO25 observer run — 2026-10-18

Branch: codex/gateway-fault-investigation; keep open until the agreed fault
repair/verification outcome. Source bfab4217adca65fe35a642e90921842053afd339,
firmware implementation unchanged from reviewed c84172b. Run started
2026-10-18 10:35:17 UTC (12:35:17 Europe/Berlin).

## Approved scope and image

Operator freshly confirmed isolated 500 kbit/s bench, gateway usbserial-0001,
ECU usbserial-6, shared GND/termination and no servo unchanged; only new wire
CH5/internal D4 to gateway GPIO25. One named gateway diagnostic flash, 30s
analyser acquisition and RX-only discovery check approved. Both serial ports
unowned and no other acquisition process before the run. No owner was killed.

Rebuilt/verified session-v2-source-fault-marker against clean bfab421. Pinned
IDF b774170ff46c393eeb5e495ea37936038d3f4f4f; console/default/bootloader logs
disabled. Single helper flash exit0, all image hashes verified, deliberate
RTS hard reset. ECU unchanged; no Arm, application CAN or motor commands.

| Identity | SHA-256 |
| --- | --- |
| Marker app | 2dcefa56edb8f959c6746e2ca1f85612a31d24153a4c2cfbdd218438f1eaf058 |
| Copied source-bound manifest | 6f339b231fa25790e66482645d739c1b637459ef98a7d8cb99a59f2ef91fcc0a |
| RX host executable | 80c1012f6fd5a7797be1474e3b83a53cdaf1da74c972dfb397330669139c1c8a |

## Observed results

- **On-device Failed diagnostic accepted for this image/boot.** One Discover
  request1 locally accepted; real correlated Report boot10333370943390487746,
  epoch0, Failed, bitrate500000. Host exit1 is the expected failed-source result,
  not healthy capture. No Start/Ready, frames or fabricated Stop. Recording
  submitted/acknowledged7, finalized; independent offline reopen exit0 retains
  Finalized7records and the same Failed report/summary. Omitted records/bytes0/0.
- **Analyser acceptance FAIL despite CLI exit0.** Explicit fx2lafw conn1.6,
  D0..D4, 8MHz, requested240M samples/no trigger. Incoming logic confirmed before
  flashing. USB transfers subsequently timed out; CLI stopped after about34.5s,
  warning `Device only sent 44452352 samples.` Archive contains44,452,352 samples,
  only5.556544s of nominal sample time, not the requested30s. Do not assume this
  prefix contains complete post-flash startup/reply or uninterrupted wall time.
- D4 has zero transitions, sampled high throughout the retained prefix. No
  complete GPIO marker frames can be decoded. This does not prove absent
  startup/execution, failed GPIO configuration or a wrong clip. D0/D1 have
  activity, including flashing traffic; offline UART byte counts673/4432 are
  not interpreted as the host diagnostic reply or application traffic.

No repeat, reset, new flash or restoration followed the incomplete acquisition.
Gateway remains on the bfab421 marker test image, not normal firmware. Ports
and analyser released. The new image responds, but reset, added observation
and changed implementation/link layout prevent assigning a historical cause.
No claim that the earlier 74a60ab silence is reproduced, repaired or explained.

## Retained local evidence and next step

Originals stay ignored in hil/artifacts/gpio25-observer-WBD2vX/: waveform.sr,
capture.log, flash.log, host.diag, host.csrs, host.log, reopen.log, copied build
manifest and exact run-once.sh. Derived offline marker-analysis.json,
inspect-markers.py and UART byte exports remain separate. No raw fixture is
promoted by this metadata receipt.

| Original | SHA-256 |
| --- | --- |
| waveform.sr | 79c5703a3cc9fabaaa3dd7d86c3abfc17a05b2c2919eca35f7dc85a7f887e5a1 |
| host.diag | 73433b5795bc7d74023f3353c5954b4365d2d3f086d996abc1b7f80b6b8cd374 |
| host.csrs | 6baee5b17ae871159f09969288cbf94369fd1489c6edd9859c9f2f3fcddde803 |

Next: offline review of the analyser transfer failure and old/new firmware
differences; agree a capture that can actually cover boot before another
physical procedure. Validate actual sample count/transport diagnostics, not
just CLI exit0. No speculative firmware repair or blind HIL retry. Historical
cause, GPIO stage observation, healthy restoration/control and actuator behavior
remain open. The branch must not merge on this diagnostic checkpoint alone.

## Follow-up — analyser-only baseline

User approved one 10-second acquisition, with no flash, ESP reset, host request
or wiring change. Same fx2lafw conn1.6, hub, D0..D4, 8MHz and log level4;
requested80M samples/no trigger. Run source bc8b7bc (receipt-only changes);
installed gateway remains bfab421 marker image, ECU unchanged. Serial ports
unowned, no other acquisition process; neither ESP port was opened.
Start 2026-10-18 12:40:46 UTC (14:40:46 Europe/Berlin).

PASS for this baseline: capture exit0, actual80,000,000 samples/10.000s;
supervisor wall10.129s, below15s deadline. No empty USB timeouts or short-sample
warning. Supervisor would interrupt only its own capture on deadline, with no
retry; it did not need to do so. Offline archive inspection confirmed 8MHz,
unitsize1 and five selected lanes. D0/D1 high and D4 low throughout, D2/D3
active. No startup markers expected without reset; D4 low is consistent with
idle output, not independent proof of clip identity/contact. No CAN decoding,
healthy gateway capture or historical root-cause claim follows from activity.

Originals ignored in hil/artifacts/analyser-baseline-wka7Uz/: waveform.sr,
capture.log, capture.stdout, status.txt and start-utc.txt. Derived metadata/
lane analysis in offline-inspection.txt. Waveform SHA-256:
61d7a818fac0bc2a7960717e8e5a240ea444bbe59ebef51b0af597c885276543.
No physical action followed, no retry/restoration, serial/analyser released.

Offline driver review explains the earlier termination mechanism: after more
than64 consecutive empty/error transfers it aborts acquisition; the prior log
has65 empty timeouts. The CLI warns about a short sample count without making
that condition a failing exit. This does not establish why USB data stopped.
The baseline shows acquisition can work on this topology, not that the shared
hub is exonerated or flashing is proven causal. Duration and device history
also differ. Next proposed experiment: capture around one controlled gateway
reset without a flash, then one RX-only discovery; it needs its own scoped
approval and complete event coverage. Do not repeat the earlier flash run.

## Follow-up — operator-coordinated reset capture

User asked for the recording/reset cue and then reported done. Source d873e41;
installed bfab421 marker image and wiring unchanged. No serial owner or other
acquisition process found. One acquisition only, same conn1.6/D0..D4/8MHz,
requested240M samples, no trigger, wall deadline35s. No flash, serial open,
host request, ECU reset or control command by the agent. User was told to
press gateway EN/reset once only after incoming logic samples were confirmed.

Started 2026-10-18 12:46:25 UTC (14:46:25 Europe/Berlin). Acquisition completed
exit0, wall30.073s, actual240,000,000 samples/30.000s, no empty USB timeout or
short-capture warning. D0/D1 sampled high with zero transitions; D4 low with
zero transitions. D2/D3 active, not decoded for CAN acceptance. No complete
marker frame or UART startup activity is present. The button press time
relative to that window is not independently established by the reply done.
Acquisition completeness PASS; reset-event coverage/startup-stage inference
UNPROVED. Absence is not a firmware/probe fault diagnosis. No repeat requested.

Originals ignored in hil/artifacts/gateway-reset-capture-kxkqVd/: waveform.sr,
capture.log/stdout, start-utc.txt and status.txt; derived marker-analysis.json
and inspect-markers.py kept separate. Waveform SHA-256:
bd443c69f8047c61c7a357f52b591ac61f83209a9a20a280ef0ea532d5439a43.
Serial/analyser released; firmware unchanged, no restoration. Next clarify
operator timing before proposing another capture or assigning a cause. A
complete capture with no event does not prove the event never occurred outside
its window. Keep investigation branch unmerged.

## Follow-up — coordinated ready/press/done reset

User explicitly proposed a tighter ready/press/done sequence, confirmed ready,
and reported done after the live capture cue. Same isolated bench/probes/no
servo; source e6d6587 (documentation only), installed bfab421 marker image
unchanged. No serial owner/other acquisition process found. Agent started one
8MHz/240M-sample/no-trigger D0..D4 acquisition, confirmed incoming samples, then
cued one gateway EN/reset. No serial open, flash, host request or ECU operation.

Started 2026-10-18 12:57:06 UTC (14:57:06 Europe/Berlin). PASS for complete
acquisition and observed startup: actual240,000,000 samples/30s, CLI exit0,
wall30.087s, no empty USB timeout, short-count or device-loss warning. Offline
D0 UART115200/8N1 contains ESP ROM banner, rst0x1/POWERON_RESET and flash boot
entry. This independently supports a reset/boot within the capture; it is not
application debug text or a v2 DiscoveryReport.

Complete D4 frames decode as 1,2,3,4,5,6,7,8,9,11. Marker1 starts at sample
time6.376549125s; marker9 at6.396075s; marker11 at6.3987655s. UART initialization
and CAN install/start returned successfully, initialization completed, and the
first guarded service step was reached. No startup-error marker10. The test
profile still intentionally enters Failed; local initialization is not healthy
CAN capture, controller/bus health or control permission. D1 has zero transitions:
no host requests were made, so request/reply markers12..16 are not expected.

The exploratory offline parser initially flagged the last frame11 incomplete
because it required a later transition after the trailer. Inspection showed
the complete250.75us high trailer followed by over23s of sampled low. The derived
parser was corrected to accept a sufficiently observed final low run; original
waveform untouched and first-pass marker-analysis-initial.json retained. This
is an analysis-tool boundary correction, not a firmware defect/repair. Observed
short highs are mostly50.625us; some preemption/jitter is visible. Do not treat
nominal delay calls as exact real-time bounds.

Originals ignored in hil/artifacts/gateway-coordinated-reset-cZd1wu/: waveform.sr,
capture.log/stdout, start-utc.txt and status.txt. Derived marker-analysis.json,
initial analysis, inspect-markers.py, uart-d0.bin/log remain separate.
Waveform SHA-256:
30a08a5e26cbc5737e05f35eb3b30643b9dcef70146651862074c570db7b5821.
No additional physical action; serial/analyser released; marker image remains.
Startup/probe observation now has positive evidence for this run. Neither the
earlier no-event window nor historical74a60ab silence receives a retroactive
cause. Next proposed check: one separately approved paired capture plus RX-only
Discover on this boot, with no reset/flash; no more button presses needed.

## Follow-up — paired discovery after the observed reset

User approved proceeding with the proposed RX-only request/capture. Source
c654571 (documentation only); same gateway0001/ECU6, isolated500k/no servo,
CH1..CH5 mapping unchanged, bfab421 marker image still installed. Operator
reports fragile contacts; this is a plausible contributor, not proof of the
historical fault cause. Both ports unowned and no other acquisition process.

Started 2026-10-18 13:05:38 UTC (15:05:38 Europe/Berlin). One D0..D4/8MHz/80M
sample acquisition, no trigger; incoming samples confirmed before one RX-only
--seconds1 host run. No flash, deliberate reset, ECU operation, Arm or application
CAN command. Capture exit0, actual80,000,000 samples/10s, wall10.084s and no
empty USB timeout/short-count/device-loss warning. Host exit1 is expected only
because a valid correlated Failed report was positively received, not because
the diagnostic exchange failed.

PASS: request1 accepted, boot8553116284644624024/epoch0/Failed/bitrate500000.
Complete D4 codes12,13,14,15 start at sample times1.353521625,1.357024375,
1.360223125,1.363502s. Actual read, request preparation and write callback
progress observed; no uncertain-write code16. No startup codes in this capture.
Offline115200/8N1 UART decode matches the diagnostic table exactly: all16 host
write bytes on D1, all46 host read bytes on D0. This separately demonstrates
physical UART output and host receipt, beyond code15's local API acceptance.
Host I/O prefix7events/62bytes, truncation=None; source omissions0/0. Stream
submitted/acknowledged7, finalized and independently reopened as Finalized7
records with the same Failed report/summary. No Start/Ready/frames/fabricated Stop.

Originals ignored in hil/artifacts/gateway-discovery-paired-JavGww/: waveform.sr,
capture.log/stdout/status, host.diag/log/status, host.csrs, reopen.log, start-utc.txt.
Derived marker analysis, UART exports and diagnostic-table byte extractions
remain separate. Both byte comparisons PASS. No raw fixture promotion.

| Original | SHA-256 |
| --- | --- |
| waveform.sr | 06a28c2df4556410a9339309920098ec6f849b0f6fa5b5ef173cf588915e72ea |
| host.diag | 50367be96f87648ed3dcf4e31b89936123ba9b6b5cbf4ca74fcdfc8a409ceb52 |
| host.csrs | f54e1f9a837b60165b0bc90b614827c2e3e688124262d740bbd047c790f1f5a7 |

No further physical action; serial/analyser released, marker test image remains.
Current instrumented startup and post-reset Failed request/reply paths are
verified for these runs. Historical74a60ab silence and first acquisition loss
remain unexplained; do not claim a reproduced wiring defect or firmware repair.
Existing regressions cover protocol/fault-diagnostic behavior, not loose physical
contacts. Next: freshly approved normal guarded-image restoration plus one
five-second receive/store/reopen baseline, no control/servo or ECU flash.
Build/verify the selected clean revision before that procedure. Keep branch
unmerged until its agreed closure or an explicit scope decision.

## Normal guarded restoration and receive baseline

User explicitly approved gateway-only normal restoration and one five-second
receive/store/reopen baseline. Same gateway0001/ECU6, isolated500k/shared GND/
termination and no servo; no probe/wiring change. Ports unowned before/after.
No analyser acquisition, ECU flash, Arm, motor/application CAN command or retry.

Selected clean source e5606f4db49a4acccadb87e0974357764f9921cc. Existing normal
build was reverified, not silently rebuilt/substituted: profile=session-v2-guarded,
pinned IDF b774170ff46c393eeb5e495ea37936038d3f4f4f, local gateway board config,
all flash image hashes and source match. Guarded enabled, source-fault disabled,
console/application/bootloader logs disabled. Marker source not selected.
App SHA-256:
7be4068c3759aac103bc06e5ae3f612687455310880a6fd37219e1d22ef3b7ab.
Copied manifest SHA-256:
548e6d1d0dc118dd512c82cf5413428381a9e710ecc63b6ceffc67339507ed9c.

Started 2026-10-18 13:19:20 UTC (15:19:20 Europe/Berlin). One normal helper
flash exit0 verified written hashes and deliberately reset the gateway. One
RX-only --seconds5 run exit0: Discover1, new boot8922296460102353963/Idle/epoch0,
Start99/Ready at capture epoch1,60 received frames (50 standard0x101 status,
10 standard0x102 heartbeat), Stop100/Stopped next_sequence60 clean=true.
Final state Stopped, stop_confirmed=true, first_fault=None; omissions0/0.
Recording submitted/acknowledged453, finalized; independent offline inspection
exit0 retained Finalized453records and matching60-frame clean stopped summary.
Original transport prefix444events/5590bytes, truncation=None.

PASS for normal deployment and this bounded CLI receive/store/reopen path.
Gateway now runs normal e5606f4 guarded-v2 firmware, not either fault image;
ECU unchanged. Serial/analyser released, no active host capture/control grant.
The diagnostic pins remain attached, but normal firmware does not emit GPIO25
markers. No claim about native legacy-H2 UI, motor control/motion, indefinite
recording/load, all future wiring states or the historical silence's cause.

Originals ignored in hil/artifacts/gateway-normal-restored-otHMh6/: copied
build-manifest.txt, flash.log, host.log/diag/csrs, reopen.log, status.txt and
start-utc.txt. Raw samples/bytes are not promoted by this metadata receipt.

| Original | SHA-256 |
| --- | --- |
| host.diag | ec48b45b4cae44a58b8947e860d165090c2cf6e30707144d6fa9b3b8fad5d8ac |
| host.csrs | 035799f2b80ba85012ab9a80d1c5532d9ca9fb40c9e07677b167486c2351add9 |

Restoration gate complete. Keep historical silence/root-cause and first USB
acquisition interruption explicitly unresolved; fragile wiring remains plausible,
not a demonstrated repair. Existing software regressions verify their stated
protocol/fault scenarios, not a recreated physical loose contact. Branch remains
unmerged pending the agreed investigation closure/scope decision. Do not
reflash/repeat this successful procedure merely to resume later work.

## User-accepted operational closure

On 2026-10-18 the operator chose to treat the incident provisionally as wiring/
connection-related, accepted the restored normal behavior, and explicitly asked
to close/integrate the investigation before starting the Tauri UI. This closes
the investigation operationally, not as a demonstrated root-cause repair.
Reflash/reset/instrumentation also changed; the exact historical cause and
initial acquisition interruption remain unconfirmed. No causal regression for
a loose wire is claimed. Preserve/reopen this evidence if the symptom recurs.

No additional hardware action accompanies closure. Installed normal e5606f4
image/ECU/probes and released owners remain as recorded above. Next acceptance
is the actual native receive/chart/record/reopen workflow, not another CLI
baseline or permission for Arm/motor/servo operation.
