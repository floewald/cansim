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
