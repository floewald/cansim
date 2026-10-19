# Runtime progress diagnostic deployment / first observation

## Scope and authority

2026-10-18: operator freshly confirmed the bench untouched and gateway GPIO25
still attached to analyser CH5/D4, then explicitly approved one gateway-only
diagnostic flash/reset and one five-second receive-only CLI check within a
20-second analyser capture. Gateway `/dev/cu.usbserial-0001`, ECU
`/dev/cu.usbserial-6`, isolated Classic CAN500000, shared GND/termination unchanged,
servo absent. No Arm, motor command, physical retry or automatic restoration.
Both ESP endpoints were unowned before flash and before the check; no existing
serial owner/analyser process was killed. Native app windows were untouched.

## Exact deployment

Clean source `9a02947ca783fb63013552f9f80f9e8eec96419b`, code4409bb5 plus
docs-only receipt. Rebuilt and independently verified the named
`session-v2-runtime-marker` profile before approval/flash, not a substituted
old build. Pinned ESP-IDF `b774170ff46c393eeb5e495ea37936038d3f4f4f`.

Local originals: `hil/artifacts/watchdog-runtime-nZKrqn/`. Selected manifest,
app binary and matching ELF were copied there before flash, without overwrite.

| Selected artifact | SHA-256 |
| --- | --- |
| App binary | `931a55c493e599b8219d18d6a922b17dd40c548356522f05381adfd28133d8fa` |
| Matching ELF | `785ae586cb4944c147be6fbbe7b9cfdfe31e4d454c3c38af93dae723f686a1b1` |
| Build manifest | `991111d6924110734ead34202403eb7d6ec8b6bc57ad93e2d76fc0b85d3171b4` |
| flash.log | `4f3de55bd985dd1c2e3f1c804f8bbf665e7b0f1c10cafa122583d760aba05951` |

Single `v2-runtime-marker-flash` succeeded: app/bootloader/partition hashes
verified, followed by the tool's expected RTS hard reset. No ECU firmware
operation. This deliberately clears the previous gateway runtime state; it
is **not** a same-state reproduction of the original silence/watchdog incident.

## Bounded measurement

Capture start 2026-10-18T20:48:27.483Z (22:48:27 Europe/Berlin), after flash.
Same targeted fx2lafw device0925:3881, bus1.6 /usb/1-1.2, firmware1.4;
no analyser firmware upload. Existing D0..D4,8MHz,160M samples, no trigger.
Agent ran one RX-only CLI invocation after capture started; no user click.
Requested duration5s after Ready; normal capture controls only, no full traffic
recording or command audit. UART/CAN wiring was not moved or reseated.

Actual capture160,000,000 samples /20.000s, exit0 /wall20.047s. No USB timeout,
device-loss or short-count warning found; neither capture/host supervisor fired.
Host exit0 by6.673s from capture start. Source/analyser closed normally, both
ESP endpoints unowned at post-check. Capture begins after deployment startup;
absence of its startup markers in this window is expected, not startup proof.

### UART and protocol results

- Discover1 -> Idle report boot16258181103326349697/epoch0 -> Start99 -> Ready1.
- 61 real Classic frames:51 status0x101 /10 heartbeat0x102. Stop100 -> clean
  Stopped/next_sequence61, Stop confirmed, fault=None, omitted records/bytes0/0.
- Diagnostics468 events /5679 bytes, truncation=None; no framing warning.
- Offline115200/8N1: D1=112 bytes exactly equal all host-accepted requests;
  D0=5567 bytes exactly equal concatenated host reads. No ROM reset banner
  appears in the captured D0 bytes. These are exact comparisons for this
  window, not a general USB delivery guarantee.

### GPIO25 progress results and uncertainty

Raw D4 has501,118 transitions. Exploratory offline decoder retained20,738
complete complemented frames under its explicitly recorded width tolerances,
and rejected143 ambiguous candidates (38 complement,65 bit-gap,37 bit-width,
3 trailer). Other unrecognized/preempted markers are not counted as complete;
the derived timeline is not lossless merely because the waveform is full.
Original `inspect-progress.py` and `progress-analysis.json` stay beside data.

Observed valid runtime code families: step4/19, alerts5/6, UART read7/8,
parse9/10, write11/12, CAN read13/14, observation15/16, dispatch17/18,
delay-entry20/resumed21. There are1341 decoded20 and1372 decoded21 markers;
unequal counts do not prove extra resumes or missing calls given decoding
ambiguity and capture boundaries. Repeated complete local sequences show
step completion, scheduler pause and resumption throughout the observation.
Maximum gap between decoded frame starts is about10.059ms.

Last complete code7 (UART read entry) at19.99627525s is right-censored by the
20s capture end; the normal first read can wait10ms. It is **not** evidence
of a hung read. No watchdog reset or last-operation fault was reproduced in
this window. Normal watchdog settings were unchanged; instrumentation neither
feeds nor disables them, but intentionally adds timing overhead.

| Observation artifact | SHA-256 |
| --- | --- |
| waveform.sr | `5e5dcf26d6a828a0e8f94fb82c24bac4c6205b3742ab6e1e0ac059171712b90d` |
| host.diag | `c8318257fbcc0e51cc3d4e443bedcd2b8e4f657422e179d82802335aed70bce2` |

## Disposition / next gate

Diagnostic deployment and bounded receive/progress observation PASS;
watchdog root-cause reproduction NOT achieved. The reset and timing-perturbing
observer may hide the prior condition. No electrical/load/long-running/native
UI/command/servo acceptance follows. No raw waveform or serial bytes promoted
to Git; this receipt is not a regression reproducer.

**Gateway remains on the diagnostic runtime-marker image above.** ECU unchanged;
normal-image restoration was explicitly outside this approved step and was not
attempted. No current live TX grant or host/analyser owner. Preserve originals;
next decide a bounded same-boot warm-attach/post-Stop/idle condition experiment
or restoration, rather than reset/retry until a failure or preferred pass.
See the [active plan](../../docs/plans/native-handshake-diagnostics.md).

## Native follow-up coordination — idle window only

Operator approved the same-boot native follow-up, unlocked the Mac and reported
the development UI live. Native automation could resolve only the older
packaged app (`tauri://localhost`), not development PID79509; no click was made
in that older window. Both serial endpoints were unowned before/after this
measurement. No reset, flash, probe change or application CAN command occurred.

One30s/8MHz D0..D4 capture was saved locally in
`hil/artifacts/native-runtime-paired-ku9YXe/` (file created23:01:15 Europe/Berlin).
The operator was cued to Connect once and, if successful, Stop/Close after5s;
no new app attempt directory was observed by23:01:49, and the operator was
informed that the capture had ended and to hold off if not yet clicked.
The operator subsequently clarified no click occurred: they expected the agent
to handle it, then explicitly offered to perform Connect in a fresh window.
**This is not a paired
native acceptance attempt:** both UART lanes stayed high with zero edges and
zero decoded bytes, so no request was measured in this window.

Capture exit0, actual240,000,000 samples/30.000s, no USB error observed.
Offline progress analysis using the preceding run's unchanged tolerances
retained30,705 complete frames and81 ambiguous candidates (37 bit-gap,
20 complement,19 bit-width,5 trailer). Repeated step/scheduler progress is
present; maximum gap between decoded starts10.048ms. Final code7 at29.994238s
is capture-end censored, not a hung read. D2 has720 edges, D3 has15,922;
neither decoded payload nor electrical completeness is claimed. Boot identity
cannot be established from idle GPIO progress, and no reply/reset banner was
captured. No watchdog/root-cause/native receive acceptance follows.

Waveform SHA-256:
`3cd56978bd0be3ed30c32d76600c457a0d125dcbd52ea37049c075987987ab79`.
Derived `progress-analysis.json` and empty `uart-d0.bin`/`uart-d1.bin` remain
beside the original, ignored by Git. Diagnostic image remains installed;
no further physical run implied. The separately authorized follow-up is below.

## Paired native failure with runtime progress

After that clarification the operator was cued during one fresh30s capture,
clicked Connect once and reported the same error. No automatic/native agent
click or second Connect, reset, flash, wiring change, Arm or motor command.
Bench/firmware/probe mapping remain as above; normal restoration was not done.
Both ESP endpoints were unowned before and after. This was intended to be a
warm attachment; **same boot identity is unconfirmed**, because no report or
Ready was received. Two native processes remained running: packaged PID77912
and development PID11236 (started23:00:48); the operator selected the development
window. Process association at the actual serial-open instant was not captured.

Local originals: `hil/artifacts/native-runtime-paired-AIe0cb/`. The app-created
attempt is `guarded-v2-8cf06c42d743d3ad8f402279f713e39e`; original `serial.diag`
was copied as `native-serial.diag` without overwrite. App prefix35 events /
48 bytes, truncation=None: three16-byte Discover writes/flushes,29 read timeouts,
zero received bytes. Last read finished1,520,176us from observer creation.
No capture Stop/Ready or command-audit finalization is inferred from this
failed setup; `capture.csrs` and its pending marker are not a finalized trace.

Analyser file created23:06:37 Europe/Berlin, exit0, full240,000,000 samples at
8MHz /30.000s. Target0925:3881, bus1.6 /usb/1-1.2, firmware1.4; no upload,
USB loss/timeout or short capture observed. Offline115200/8N1 D1 decoded48bytes
exactly equal all accepted host writes; D0 stayed high with zero edges/bytes,
matching empty host reads. No ROM reset banner was captured. Independent
clocks are aligned by the three requests, not by wall-clock estimates.

| Capture-relative observation | Time / evidence |
| --- | --- |
| Last complete progress frame | Step-entry4 at6.910112500s |
| Next incomplete GPIO frame starts |6.910443875s; malformed/unfinished, not a valid operation code |
| Last transition in that partial burst |6.910583250s, then low until7.809569375s |
| First request on gateway RX |6.992558625s; later requests7.517120250s and8.042211875s |
| Last gateway CTX pulse ends |7.730271250s; D2 high thereafter |
| Last GPIO25 transition |7.809569375s, then high through capture end |

The partial marker begins about82.115ms before the first request edge. This
does **not** timestamp the native port-open call: original I/O observation
starts after open, and EN/GPIO0/control lines were not measured. There are no
complete UART parse9/10 or UART write11/12 markers anywhere in this capture.
An interrupted observer cannot identify the exact failing SDK/code line.

Exploratory progress decode:7,080 complete frames,12 rejected candidates
(1 complement,4 bit-gap,6 bit-width,1 incomplete), using the same tolerances as
the first run. Delay20/21 both decoded483 times before progress disappears;
matching aggregate counts are not a lossless call audit. This long cessation
is **not** the previous run's capture-end-censored read marker.

Offline CAN500k decoder reports94 ACK slots and80,910 NACK slots;16 ACK-delimiter
warnings are preserved. Timestamped ACK-only re-decode agrees on counts: last
ACK begins7.730269500s, first NACK7.830273375s, last NACK29.999935625s.
These are derived slot annotations, **not** unique
frames, ECU identity, successful application TX or an exact physical root cause.
Increased D3 activity and lost D2 pulses are independent of the UI's timeout;
they support a wider gateway/controller/electrical interruption, not merely a
missing chart update. Raw D3 has3,725,981 edges, D2 has188, D4 has170,193.

| Artifact | SHA-256 |
| --- | --- |
| waveform.sr | `d493c9a9ad429df9f52353dc55bb19868505e7fb928a9db41206737e51403374` |
| native-serial.diag | `f5debcef41f36874dd4de7e5093e3b53fc9fea1a6cdb1e9c3a5a036213b63211` |

### Boundary assessment / next discriminator

| Hypothesis | Evidence and limit | Next useful check |
| --- | --- | --- |
| UI parser alone loses a gateway reply | No reply edges on D0; requests exactly reach probed RX, while GPIO/CAN behavior changes. A parser-only explanation does not explain these observations. | Preserve host/waveform equality; do not repair parsing speculatively. |
| Opening serial changes reset/boot control | Progress stops before wire request; native open can precede first logged write. No EN/GPIO0/control-line observation or reset receipt. | Observe EN/reset alongside existing lanes in a separately approved run. |
| Firmware/interrupt/observer stall | Complete step/scheduler progress ends during a partial marker; no subsequent parse/write marker. A GPIO observer/probe fault or external reset can look similar. | First distinguish external reset; inspect SDK/observer only against that result. |
| Electrical/power/probe interruption | Previously fragile contacts; EN, supply integrity and simultaneous contact continuity unmeasured. Multiple changed lanes reduce the adequacy of a TX-clip-only explanation but do not rule out wiring. | Check reference/contact and named reset observation; do not claim software cause. |

Source inspection only: `open_serial_explicit` uses serialport4.10.1 defaults,
115200/50ms, with no explicit DTR/RTS policy. Its pinned `TTYPort::open` sets
termios/baud; default `dtr_on_open=None` does not explicitly set DTR and there
is no explicit RTS write in that open function. **This neither proves stable
physical reset lines nor establishes a native-versus-CLI difference:** both
current v2 entry points use this opener, and the older CLI pass included a reset.
Do not add an unmeasured DTR/RTS workaround or disable a watchdog.

Status: native failure reproduced with new runtime evidence; cause and fix
remain open. Gateway diagnostic image remains installed, ECU unchanged,
source/analyser released. Preserve state/no retry for now. Proposed next
physical discriminator needs a power-off probe attachment and fresh named
preflight; no EN probe change or new run is authorized by this receipt.

## Six-channel native acceptance / EN comparison

Operator reported adding CH6/D5 to the gateway's labelled EN pin and approved
the next capture. CH1..CH5 mapping unchanged, GPIO0 not probed, no servo or
firmware change. Operator subsequently clarified the probe was attached first,
then **both ESPs were unplugged/reconnected**. This confirms an intervening
power cycle, not safe power-off attachment order; future probes must be attached
with target power already off. Gateway0001/ECU6 endpoints were present/unowned;
no serial owner was killed or opened by the agent.

One30s/8MHz D0..D5 capture, no trigger, local originals in
`hil/artifacts/native-en-paired-JJF60y/`; file created23:19:31 Europe/Berlin.
Full240,000,000 samples/30.000s, exit0, targeted fx2lafw0925:3881 firmware1.4,
no USB upload/loss/short acquisition observed. Operator clicked Connect once,
reported success, then confirmed Stop capture and Close resources. No reset,
reflash, Arm, target or reconnect. Actual source duration was about24.9s after
Connect, longer than the proposed5s; Stop/Close are outside the30s waveform,
not silently assumed to be covered by it.

App attempt `guarded-v2-7b06a66931fc827a2752b948c7e3b82e`:

- Discover1 -> Idle report, boot15650324234046650175/epoch0 -> Start99 -> Ready1.
  Ready device time79,725,716us is inconsistent with an application restart
  immediately before this reply. This boot differs from the first CLI run;
  its intervening cause/time are not established by this observation.
- 299 frames:249 standard0x101 status /50 standard0x102 heartbeat, all retained
  evidence concerns=None. No framing warning in the reopened prefix.
- Stop100 -> clean Stopped/next_sequence299. Final source summary: Stopped,
  Stop confirmed=true, fault=None, omitted records/bytes0/0.
- Original serial diagnostics2405events/26,621bytes, truncation=None;
  112 accepted write bytes /26,509 read bytes. Observed duration24,967,536us.
- Offline waveform UART D1=64bytes, exactly the Discover+Start prefix of host
  writes; D0=10,870bytes, exactly a prefix of host reads. The analyser ends
  before Stop and the remainder of reception. **Not whole-attempt equality.**

### EN and execution observation

D5 high initially/finally, exactly two transitions: falling19.675957625s,
rising19.675998125s, digital low interval40.5us. First host request on D1 begins
19.755247750s,79.249625ms after EN rises; first TX response begins19.779889125s.
This establishes a brief sampled EN excursion before bytes, not a measured
host-open timestamp, analogue reset threshold or successful reset.

Progress continues across that interval: UART read-entry7 at19.667338875s,
read-return8 at19.677046375s, CAN read13/14 and alert5 afterward. No complete
boot/start1/2/3 marker or ROM reset banner was captured. A newly reported
Ready uptime near80s plus continuing local execution does not support an
application reboot at that EN pulse in this successful run. It does not rule
out an internal reset elsewhere or explain EN behavior in the **failed** run,
where EN was not recorded.

Exploratory GPIO decode30,800 complete frames /236 ambiguous candidates
(98 bit-gap,78 complement,60 bit-width); maximum gap10.048ms, repeated
step/scheduler/parse/write progress through capture end. Raw D4 has744,864
edges, D2 has720, D3 has15,888. Observer overhead and decoder ambiguity remain;
this is not normal-firmware load/timing acceptance or a lossless operation log.

### Storage and disposition

After resource close, the first copied `native-capture.csrs` was an incomplete
2454-record prefix with no final summary. The operator was asked to finish
traffic recording and audit in the same window; the operator confirmed both
buttons clicked. Subsequently the original
traffic file grew from112,686 to112,726bytes and its pending marker disappeared.
A second, separately named copy `native-capture-final.csrs` reopened with the
real offline reader: **Finalized**,2454verifiedrecords and the clean299-frame
summary above, exit0. Original incomplete copy is preserved, not overwritten.
Audit grew74->96bytes and its pending marker disappeared; audit was not
independently reopened in this receipt. No audit finalization/control claim
is substituted for source Stop or trace completion.

| Artifact | SHA-256 |
| --- | --- |
| waveform.sr | `8198a521b6778c3fc1cb3fb79ec349bfeb2c3601700ba6cd47ad52e72a7e96a7` |
| native-serial.diag | `7710258dc924dd07a12e65e4cc009e33e634e6e5d7cccb241c00f621c9fdab21` |
| native-capture-final.csrs | `bc59b0468e55fbab9dafe1502eb05c2760237347685387c9cecf4f57921bd90f` |

Native discovery/receive/Stop and finalized trace reopen PASS for this attempt;
intermittent root cause remains unresolved. EN monitoring now works but the
failure was not reproduced with EN observed. No wiring/reset-control workaround,
watchdog change or additional markers justified by this pass alone. Source and
analyser released, diagnostic image remains installed, ECU unchanged.
Next proposed discriminator: one same-boot warm Connect after this confirmed
Stop/Close, with six lanes and bounded original diagnostics; no reset/flash or
repeat-until-pass. It still needs coordinated operator readiness/preflight.

## Operator warm reconnect — host evidence only

Operator reported another successful Connect, Stop and audit Finish before
the next analyser window had been started. **There is no waveform/EN observation
for this attempt.** Do not associate it with the preceding30s capture or claim
six-channel acceptance. Agent opened neither serial endpoint and did not request
another retry. Both endpoints unowned at subsequent inspection.

App attempt `guarded-v2-f2e4a32e09ce3c04308b3edbbd2776cb` around23:25 Europe/Berlin;
local copies/derived output in `hil/artifacts/native-warm-observation-l8PNdF/`.
Original diagnostics1093events/12,632bytes, truncation=None, last read completes
11,752,767us. Offline analysis concatenated original read chunks and used the
repository's actual v2 envelope/session/evidence codecs, not guessed payload
offsets (`inspect-diagnostics.rs`, `diagnostic-decode.txt` local only):

- Report boot15650324234046650175, epoch1, stateStopped: same reported boot as
  the previous successful native attempt.
- Ready epoch2/predecessor1, next_sequence299, device_time391,746,186us;
  fresh nonce retained in original evidence.
- 140 decoded evidence packets; matched Stopped identity/epoch2/nonce,
  next_sequence439, device_time403,390,536us, disposition=None.
- No undecoded trailing bytes; decoder exits0. This is byte/grammar evidence,
  not a substitute for an application source summary or physical CAN probe.
  No Arm/target packet among the three host writes (Discover, Start, Stop).

Original `capture.csrs` remains44,062bytes with a pending marker; real archive
reader reports Incomplete/938verifiedrecords, no final receipt,119 CAN frames
(99 status/20 heartbeat) ending sequence417. It does **not** retain all140
evidence packets or the Stop. Recorder admission appears to have ended earlier
than the source; the exact clicked action is not confirmed. The operator was
asked to Finish traffic recording but replied uncertain whether only audit
was finished. Do not label the trace finalized or overwrite its prefix.
`commands.audit` is96bytes with no pending marker; audit was not independently
reopened here. Existing UI disables trace Finish after deliberate recording
admission-close, so do not retry hardware to resolve a storage/UI question.

Original serial.diag SHA-256:
`a615a23b1078decd76f53cb04ddc5a27dd476ba1516290ac8cc58960384a5039`.

Result: same-boot post-Stop native reconnect and matching Stop reply observed;
the claim that every post-Stop reconnect fails is contradicted. Intermittent
cause remains open. No EN/reset conclusion, finalized recording acceptance,
normal firmware/load acceptance or fault-resolution claim. Firmware/wiring
unchanged by agent. Do not repeat unchanged Connect attempts; next useful
preparation is bounded host open/close timing and process provenance, or a
failure captured with EN already monitored under an agreed condition experiment.

## Native connection lifecycle receipt — 2026-10-19

Operator explicitly confirmed ready and HIL unchanged before this single run:
gateway0001/ECU6, isolated ClassicCAN500000, shared GND/termination unchanged,
servo absent, CH1..CH5 unchanged and CH6/D5 still on gateway EN. Both serial
ports were unowned; neither owner was killed. User deliberately clicked one
Connect, then reported resources closed. The earlier agent observation of an
active port preceded closure; subsequent ownership checks show both ports
released. A greyed Stop button after stopping is not evidence of continued
capture. No flash, reset, Arm, motor target, probe change or second Connect.

Repository checkpoint9c72631, clean before run. Running development process
PID15518 was already rebuilt with the companion; its own exported build
identity is **a102edc4a53ca75b052e1d63a661dc83da1b361e, modified**, debug/macOS
aarch64/unbundledExecutable. Do not call it a clean9c72631 executable or a
binary attestation. Installed gateway remains the9a02947 runtime-marker image
documented above, with observer overhead; no normal-image acceptance claim.

Originals stay local in `hil/artifacts/native-connection-en-dU3nzK/`.
Targeted fx2lafw1.6 /usb/1-1.2,0925:3881 firmware1.4; no upload required.
Full240,000,000 samples at8MHz =30.000s, six enabled digital lanes D0..D5,
no trigger, exit0 and no capture/device-loss error observed. Offline UART
decoders used explicit no-scan input and115200/8N1/non-inverted, no warnings.

Attempt `guarded-v2-975ec652b98c80911b6b6c2c24f43da0`:

- Original serial prefix2376events/26,360bytes, truncation=None.112 written
  bytes,26,248 read bytes; last observed event24,821,735us from wrapper clock.
- Real repository codecs decode all ingress packets without trailing bytes:
  DiscoveryReport boot15650324234046650175/epoch2/Stopped -> Ready3 with
  next_sequence439 ->296 evidence packets -> Stopped/next_sequence735,
  disposition=None. Same boot identity as both earlier native passes; Ready
  device time29,108,692,202us (~8.09h) is not a fresh application boot.
- `connection.diag` exported all four ordered events, retention incomplete=false:
  openerEnter10,848us /returned148,131us (ok); portDropEnter24,970,388us /
  returned25,025,428us. Opener callback137.283ms; underlying Rust destructor
  55.040ms. Callback includes wrapper construction, not individual OS syscalls.
  Process token `15518-18dfd6dc61c217f0`. Clock origins remain separate; do not
  subtract lifecycle and byte-log timestamps as if they shared zero.
- Waveform D1 decodes64bytes and D0 decodes21,780bytes, each an exact prefix
  of the corresponding host byte sequence. First request at9.499795875s,
  first reply9.523867625s. Source continues for roughly24.8s after attachment:
  Stop/port drop occur beyond the30s waveform. **Not whole-attempt UART
  equality or a waveform-observed Stop.**

### EN and progress

EN/D5 initially/finally high.12 sampled transitions span9.420238250s through
9.420284625s (46.375us); the first continuous low interval is34.250us,
followed by several one/few-sample transitions. Last transition precedes the
first request by79.511250ms. These are digital samples, not analogue voltage,
ringing diagnosis, reset threshold or measured alignment to an OS syscall.

Valid progress7 (UART SDK read entry) at9.415559375s and8 (returned) at
9.425266750s bracket the EN interval; normal CAN/step/scheduler progress follows.
Exploratory width-tolerant pulse analysis retains30,585 complete frames and
574 rejected/censored header candidates; final valid code6 at29.998609250s
is capture-end censored, not an inferred hang. The local script and its width
bounds are preserved with the waveform. Ambiguity/observer overhead prevent a
lossless-operation-log or representative-timing claim. Together with same boot
identity/uptime, this run does not demonstrate a reboot at the EN disturbance.

### Storage and next step

Both diagnostics exported after closure and are preserved separately. At the
inspection, traffic/audit pending markers still exist; the operator was asked
to Finish each without reconnecting. The copied `native-capture-prefix.csrs`
independently reopens with the real v2 reader as Incomplete,2423verifiedrecords,
no final capture receipt (expected nonzero inspection status for an unfinished
container). Do not substitute the clean Stop reply for finalized storage.
No pending marker was deleted by the agent; no app/serial owner was terminated.

**Subsequent storage completion:** by07:34 Europe/Berlin the original traffic
file grew111,414 ->111,454bytes and both pending markers disappeared. A separate
`native-capture-final.csrs` copy independently reopens Finalized with2423verified
records, confirmed Stop/296frames, fault=None and omitted records/bytes0/0,
exit0. Original prefix copy remains preserved. Audit grew74 ->96bytes; a
separate final copy was retained but not independently decoded. No new physical
attempt was needed. This supersedes only the pending storage status above.

| Artifact | SHA-256 |
| --- | --- |
| waveform.sr | `8fb25823e739de912deced68ff83fe1aff93a6feb1339e21f6b9e555a648604f` |
| native-serial.diag | `710c362d7f6f5857cc9250baabc2da6c71bd83138795c2f428b7155293844ded` |
| native-connection.diag | `eddcfffe88447576a79329fe3a8bcd43ed3fb7897fdafee7dbf2058762cd8100` |
| native-capture-final.csrs | `cbccef62c60d2d7d98b912cf8be48280a363bb437dedde9979b47f0b7d2f7d35` |
| native-commands-final.audit | `6cc2fe05291ba38d41b208750088637db8d15cdfdf2dada30f8cdad3a16c1b5d` |

Result: native same-boot discovery/receive/clean Stop and new companion export
observed. The historical intermittent failure was not reproduced or repaired;
EN disturbance is not by itself proof of reset or cause. Gateway diagnostic
image/wiring remain unchanged, ports/analyser released. Keep investigation
branch unmerged. Storage result is preserved above; the subsequent
[offline opening analysis](../../docs/plans/native-handshake-diagnostics.md#offline-serial-opening-and-reset-control-analysis--2026-10-19)
is complete. Next verified GPIO0/BOOT observation needs its own bounded
procedure; no unchanged retry or firmware restoration implied.
Documentation validation:237 Markdown files and Git whitespace checks PASS;
no source/firmware change or new software-test claim in this run receipt.

## Operator return — EN-only observation — 2026-10-19

Operator returned and identified the BOOT signal-side solder pad by continuity
to known GND only while pressed, but could not securely attach a clip. Chose
EN-only observation with existing UART/CAN/progress probes; CH7 stays disconnected.
Fresh confirmation: gateway0001/ECU6, isolated500k bench unchanged, servo absent,
ready at development window. Both endpoints unowned before/after, no analyser
owner conflict. One30s/8MHz D0..D5 capture plus one cued native Connect, then
operator-reported resources closed. No flash, manual reset, Arm, target, second
Connect or firmware change. No claim of a same-boot/power-cycle-controlled trial;
the exact preparation power-cycle history was not explicitly reported.

Local originals/derived scripts/hashes and full procedure:
`hil/artifacts/native-en-return-96qgHb/README.md`. Repository f902ec1 clean before
run; actual exported development executable69f51aa modified, PID36305. Current
HEAD is not executable/firmware attestation. Diagnostic runtime image remains.

- Full240M samples/8MHz, exit0, no capture/device-loss warning observed.
- Attempt4e1c628a: original1299events/14916bytes, truncationNone. Product codecs
  decode112written/14804read bytes: Discover/Start/Stop, matching Report/Ready/
  Stopped,166Evidence,no packet errors/trailing bytes. Ready epoch1,nextseq0,
  deviceTime352756845us;Stopped nextseq166,dispositionNone. Boot8789880667483285742
  differs from prior boot15650324234046650175; not a warm same-boot comparison.
- Native opener138.199ms/destructor56.274ms, all4events retained. Separate host
  clocks and callback scope remain explicit; no OS syscall/electrical causality.
- Offline decoder **named** bindings D0/D1 give8141TXbytes/64RXbytes, exact
  prefixes of host streams. First exploratory numeric bindings emitted
  channel-not-found warnings and defaulted to one lane; those outputs discarded
  from conclusions. Valid named decodes have no warnings. Source waveform unchanged.
- First request22.397818750s/reply22.426995375s: waveform sees91Evidence only;
  later Stop is host-only evidence, not complete paired UART equality.
- EN12sampled transitions22.316189500..22.316256000s (66.5us), last transition
  precedes request81.562750ms. Progress21then4 brackets EN and execution
  continues;30770complete exploratory markers/264rejected-or-censored candidates.
  No observed reboot at this digital disturbance. No analogue voltage/reset
  threshold or GPIO0/download-mode conclusion follows.
- Initial trace unfinalized1325-record prefix; after storage-only Finish request,
  pending markers disappear and trace61914->61954bytes. Independent final
  product-reader reopen PASS:Finalized1325records,166frames,Stopconfirmed,
  faultNone,omitted0/0. Audit74->96bytes, retained but not independently decoded.

Successful receipt/persistence is verified; the intermittent silence did not
recur. No new software regression or repaired root cause claimed. Stop here,
keep branch unmerged, and agree a genuinely new discriminator or secure GPIO0
access before more physical attempts; do not repeat unchanged until failure/pass.
