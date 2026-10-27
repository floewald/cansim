# Paired gateway opening — handshake deadline captured, 2026-10-25

## Approved scope and identity

After the prepared check, the user freshly confirms unchanged HIL:
gateway0001/ECU6, isolated500k Classic CAN, shared GND/termination, servo
disconnected and unpowered, same eight probes and PulseView closed. Both serial
ports are present and unowned before/after; no other acquisition/observer is
running. No owner is terminated. Source is clean tracked head `19f4d9d` on
`codex/servo-workspace-demo`; the user's untracked PulseView preset is preserved.

Installed gateway basis remains the last normal-main restoration,
source0ef2118/app63f8d9c8 plus unchanged operator confirmation, not a fresh
readback. ECU6 is not accessed. The manifest records exact wrapper/gate/verifier/
saved-analyser hashes; the supervisor validates sigrokc91957a7 and helper20b18fc2.
Normal firmware has no GPIO25/26 progress/crash witnesses.

One invocation only:

```text
python3 hil/host/paired_analyser_check.py --approved-single-rx-check --output target/cansim/paired-check-20261025-19f4d9d-once
```

No second opening, manual retry, reset, ESP flash, Arm, motor command or ECU
operation occurs. The saved observer itself performs its existing bounded
discovery retransmissions within this one opening: three Discover#1 writes,
not three connection attempts. No Start or Stop is sent after failed discovery.
Thus “no retry” here means no repeated run/opening; it does not mean one wire
Discover transmission. Preserve this distinction in future run descriptions.

## Actual result

**FAILED handshake, complete analyser evidence.** At about1.639helper-host
seconds the owner reports `capture-control reply deadline expired; device
boundary unconfirmed`. Zero admitted CAN frames, Stop unconfirmed, fault
retained, omitted records/bytes0/0. The helper holds the same port until30s
from its start, closes resources and returns1. Capture returns0; wrapper
correctly returns1 and saves `failure.json`, not a passing `verification.json`.
No fault latch is bypassed or recovery attempted.

The analyser retains all50M samples at nominal2MHz over25seconds, eight named
lanes,2442completed nonzero transfers, no bad transfers or source concerns.
Offline-only inspection after closure gives:

- All48accepted host-write bytes appear identically on probed RX0/GPIO3,
  decoded1152008N1 with no warnings/stderr. This includes the three16-byte
  Discover requests from the same opening.
- TX0/GPIO1 remains high with zero edges for the entire acquisition. UART
  decoder output is empty, matching zero host read bytes. No UART boot/watchdog
  signature is observed; that does not establish internal reset cause.
- EN has16digital transitions: a main low interval of161nominal microseconds,
  then seven0.5us low excursions before settling high. GPIO0 has one5.5us low
  interval. These are thresholded digital observations, not analogue voltage,
  minimum-voltage duration or reset qualification.
- The EN event begins at2.003997nominal sample seconds, before the first host
  RX0 request edge at2.0825035sample seconds. These times share the waveform
  clock; no subtraction from helper/host clocks is used.
- CTX has70edges and its last edge at2.8190695nominal seconds. CRX has3,869,758
  edges through the window. This changed digital activity is not a decoded CAN
  error diagnosis, frame count or proof of electrical safety/controller state.
- GPIO25/26 have zero edges. Their silence is not progress-loss evidence in
  the installed normal image.

The original host diagnostic finishes without truncation, retaining34events/
48bytes. Both serial endpoints are unowned after resource close and no capture
or helper remains. Firmware/wiring are unchanged; gateway functional recovery
is unknown and no automatic restoration is attempted.

## What this narrows, and what it does not

The headless path reproduces the handshake failure, so UI involvement is not
required. Request loss before the observed MCU RX lane is not an explanation
for these bytes: all48arrive correctly there. A reply lost only in the laptop/
USB reader is also insufficient, because the independently observed TX lane is
silent. The next fault boundary is gateway output/runtime/reset/control state,
not merely host packet parsing. UART decoding cannot prove firmware consumed
the requests, nor which internal state prevented output.

EN/GPIO0/opening-path involvement is supported as a hypothesis, not a root-cause
finding. The earlier successful normal-image pair also has EN/GPIO0 excursions:
main EN80.5us plus1us, GPIO05.5us. The failed run's longer EN interval is a
measured difference, not proof that it caused the failure. Neither run supplies
analogue EN/3V3/DTR/RTS voltage or internal task-state evidence. A watchdog reset
is **not confirmed** by this run; a handshake deadline **is reproduced**.

Stop physical trials. The next safe step is offline comparison of these
successful/failed opening records to select one discriminating experiment;
new probing, control-line tracing, reset or diagnostic firmware requires its
own scope and current permission. Do not reopen until green, declare incident#86
fixed, or let this block unrelated software-only workspace/recording work.

## Retained evidence

All original waveform/log/host I/O/parent receipts, invocation manifest and
failure receipt remain local under
`target/cansim/paired-check-20261025-19f4d9d-once/`. Derived `analysis.json`,
`failed-pair-analysis.json`, failure UART annotations/stderr and the saved
offline-only `inspect_failed_pair.py` are alongside them, separately named;
no original or earlier run is overwritten. Successful paired verification is
not forced past the helper fault. No raw physical data is committed.

Waveform SHA256:
`0d21bd49e42220aae9a52b85fb4813e6ee26355b142443653257ad748a0f0652`.

## Offline comparison and observation gate

The user subsequently authorizes continuing until blocked or a HIL adaptation
is needed. This follow-on uses saved files and source only: no new capture,
port access, firmware change, reset, command or probe movement. Original waves
are unchanged. Derived scripts/excerpts/decoder output/JSON remain local under
`target/cansim/opening-comparison-20261025-SO3uX6/`, including
`compare_saved_can.py` and `decode_ack_transition.py` for reproducibility.

### Request and CAN comparison

All three16-byte Discover requests in the failed wave are byte-identical to
the first Discover from the successful normal-image pair. Their decoded data
intervals are2.0825125–2.083888s,2.6208765–2.622252s and3.1039805–3.105356s
on the failed waveform's nominal clock. Wrong request bytes/framing on the
probed RX lane do not explain the contrast.

File-only sigrok CAN decoding uses explicit500k/70percent sample point on CRX.
The2MHz recording gives only4samples per nominal CAN bit; clipped initial
frames are excluded and decoder interpretation is not analogue validation.
In the2.8–3.02s excerpt:

- The successful run has two decoded `0x101`, DLC8 frames with ACK and no
  selected decoder warnings, consistent with regular100ms traffic.
- The failed run's last decoded ACK is at2.8190675s. It matches the final CTX
  ACK pulse, whose last edge is2.8190695s. The next `0x101`, DLC8 frame has NACK
  at2.9190735s, followed by repeated same-identifier/same-CRC attempts.
- This excerpt has370NACK candidates:16with ACK-delimiter/EOF warnings and
 354without selected warnings; the latter have no reported CRC error. Initial
  clipped-frame artefacts in other excerpts are not counted as a new bus fault.

This narrows the dense late CRX activity to unacknowledged retransmission-like
traffic, not healthy high-volume reception. On the reported two-node bench,
gateway CAN participation is lost as well as UART response. It does not identify
whether reset, CPU/driver state, transceiver/power state or another controller
condition removed that participation.

### Source and historical comparison

Gateway source is unchanged from the restored0ef2118 image. UART0 flow control
is disabled and its pins are explicitly GPIO1/3; no application EN/DTR/RTS
operation is added. The ordinary Source-failure path retains one bounded
read-only Failed discovery reply. Rebuilding the existing portable target and
running `h1_guarded_v2_platform_tests --failed-discovery-regression` passes its
fault/diagnostic guards and healthy-Idle near miss. This is fake-SDK software
evidence, not proof that the failed physical MCU reached that code. Other
failure domains/blocked SDK calls remain possible.

The retained deployment manifest/sdkconfig show application console and
bootloader logging disabled, interrupt watchdog enabled at300ms, task watchdog
enabled with5s timeout and task-watchdog panic disabled. Consequently absence
of application diagnostic text is weak negative evidence; do not infer a reset
reason from silence or assume every watchdog has the same behavior. The pinned
SDK interrupt-watchdog source configures an interrupt stage and a later system
reset stage; it does not show which stage executed in this physical run.

Read-only reference to the parked branch, without checkout/cherry-pick:
`20932b5:hil/fixtures/serial-opening-2026-10-20.md`. The historical diagnostic
image shows TG1WDT_SYS_RESET at7.559660125s after EN6.659637375s: about900.023ms.
This run loses ACK participation between815.071and915.077ms after EN. That
interval contains the older900ms signature, so a similar watchdog/reset path
is plausible again. Different profiles/instrumentation and absent current reset
text prevent identifying this as a confirmed watchdog or common root cause.

| Hypothesis | Current evidence | Next discriminator |
| --- | --- | --- |
| UI or bad request/host-only reply loss | Headless failure, known-good request bytes arrive at RX; TX is silent | Not sufficient to explain this run |
| Ordinary latched CAN Source fault alone | Existing Failed-discovery path remains testable; physical execution unknown | Internal startup/runtime/reset evidence |
| Opening-related reset/control or power interaction | EN/GPIO0 events, loss of UART and later CAN participation; historical timing match | DTR/RTS versus EN and3V3 observation |
| Exact driver/electrical cause | Not measured; no analogue margins or actual USB control requests | New observability, not identical reconnect trials |

### Stop condition reached

Further cause discrimination needs an agreed observation change: accessible
DTR/RTS probe points (potentially reusing the inactive GPIO25/26 analyser lanes,
without moving them yet), analogue EN/3V3 measurement, or separately scoped USB
control-request tracing with suitable access. Existing GPIO0 is now observed;
historical notes saying it was inaccessible describe the older setup only.
The DSO138 is single-channel, so it cannot measure both analogue rails at once;
any scope/probe plan must respect the actual available equipment.

No diagnostic reflash is proposed merely to recapture a known signature. The
present evidence cannot justify a firmware fix, removal of safety latches,
watchdog timeout change, capacitor addition or forced control-line policy.
Stop at this observation/HIL gate; do not spend further attempts on identical
openings. Software-only workspace and recording backlog work can continue
independently if selected by the user.
