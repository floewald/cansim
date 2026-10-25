# Preserved task-witness redeployment and baseline — 2026-10-25

## Authorization and exact deployment

After the powered-scope deadline observation, user approves temporary deployment
of the exact preserved diagnostic image, normal post-flash reset, passive
healthy-baseline qualification and one bounded receive-only opening/capture.
The user freshly confirms gateway0001/ECU6, isolated500k/shared GND/termination,
servo disconnected/unpowered, same eight probes and PulseView closed. Scope
stays powered on EN/GND; its deployment/reset trigger is not incident evidence.

Flash begins from tracked-clean a366840; only documentation receipt updates
follow, and the user's PulseView preset is preserved. No firmware rebuild,
source checkout or diagnostic-source merge.
The eight existing exact-artifact replay tests pass. Saved replay implementation
SHA256613c8177 and copied B bundle validation match; its ROOT alone points to
the new evidence directory. Original A/B executor is not run because it would
automatically open before baseline qualification and scope re-arm.

Preflight finds both endpoints present/unowned and no independent acquisition,
helper or flasher. Observed board configuration4eb46c81 and SDKb774170f match.
One flash writes the exact preserved task-witness tuple:

- Profile `session-v2-task-witness`, sourcece680401326265f743293001de15b1a1af6e9aab.
- Application SHA256 `42d26756ac3399cdb1c33bb31fc3544ded59ad98d3046898ddb3fd021db0ca26`.
- Bootloader SHA256 `f8cd3054d916c318798b56beeda5a512d8b6dd5c6344bb18ee9c389a8d365c77`.
- Partition SHA256 `7f00b6c042a89b15b0cac534f82ed988caf29278ff5700b0c511eb1b5bb7c820`.
- ELF SHA256 `5a8548e0346076f0837fbc1637b9a108290e47316e8cb04efd3cd7273d1ceac5`.

All three writes report verified hashes, flash exits0 and performs its normal
RTS hard reset. No retry, extra reset, ECU access or application CAN command.
Both ports are free afterward. **The diagnostic image is now installed, not
the previous normal-main image.** Restoration is not performed or silently
assumed; a later restoration needs an explicitly scoped action.

## Passive baseline

One separately recorded analyser-only capture after flash: explicitfx2lafw1.4,
2MHz,50M samples/eight established lanes, no ESP opening. Acquisition exits0;
offline analysis confirms all50M samples and2442 completed nonzero transfers,
no source concerns. Saved source classifier accepts the final source receipts;
this is not a live task-progress/opening timing gate.

- GPIO26:228 edges, intervals110.0015–110.002ms, none outside80–120ms.
- CTX:600 transitions; CRX:13200 transitions.
- File-only CAN decode:300 frames, identifiers0x101/0x102, all300 ACK slots
  acknowledged, no decoder stderr or frame warnings in the annotations.
- UART0 TX/RX, GPIO25 diagnostic console, EN and BOOT stay high/no edges.

This observes current application-loop progress and CAN acknowledgement before
the planned opening, rather than starting from the previous retained failure.
It does not prove UART protocol readiness, complete startup, absence of a prior
reset, analogue EN/3V3 stability or the historical root cause. CAN decoding has
four samples/bit and is derived evidence, not analogue bus qualification.

Raw artifacts, exact copied bundle, original manifest, parent timestamps and
logs remain local under `target/cansim/task-witness-redeploy-20261025-mo05swu1/`.
Baseline waveform SHA256:
`cd535b771fb8ceceb9db7f8c6573011693bccf1329377b513fb1037f6009e1ac`.

## One approved opening and powered EN scope

Operator confirms "Scope Running; settings and HIL unchanged" after re-arm at
DC/1V/div/0.5ms/div/Single/falling2.49V. One new acquisition calls the existing
versioned analyser opening supervisor, with its source hashes retained in the
run manifest. Neither the old A/B auto-opener nor strict live witness gate is
invoked. The separate passive baseline is not continuous live timing
qualification; no precise physical-clock/causality claim is made.

Capture/helper both exit0; one Discover/Start/Stop sequence,60 received frames,
clean confirmed Stop, no reported fault or record/byte omissions. Resources
close after the bounded hold; both ESP ports are free. No retry, reset, flash,
control/Arm, ECU access or probe operation occurs during this experiment.

The full25s capture has50M samples and2442 completed nonzero transfers, no
source concerns. Offline reuse of the source/UART/Stop subchecks confirms all
5478 retained host-read bytes equal TX0 wire bytes and all112 accepted
host-write bytes equal RX0, without UART warnings or decoder stderr. This is
labelled diagnostic-profile subcheck reuse, not normal-image acceptance.
File-only CAN decode finds300 frames and300 ACKs throughout, no NACKs or
frame warnings. GPIO25 console and BOOT have no transitions; no reset/watchdog
text is observed. Device time in Ready is176327965us: this reply is not from a
fresh immediate post-opening boot. Later same-session evidence reaches clean
Stop; absence of console text alone is not reset-proof.

EN has a six-edge cluster starting at nominal2.077482s: first continuous
digital-low181.5us, total edge envelope185.5us. Operator reports HOLD and
sends the frozen EN photo, retained as `opening/scope-en-hold.jpg`. The photo
shows another drop/recovery, roughly1.3V minimum relative to the displayed zero
marker and1V/div. This remains an uncalibrated estimate, not a reset-threshold
or sub-bandwidth transient verdict. Scope and analyser clocks are not aligned.

### Retained GPIO26 anomaly

The230 GPIO26 edges include a short0→1→0 pulse at nominal2.077489–2.077497s,
8us long, beginning7us after the first digital EN fall. These two transitions
are preserved in `en-gpio26-cluster.json`, not filtered into a manufactured
strict witness pass. All other raw adjacent intervals are92.192–115.002ms;
the92.192ms interval begins at the extra pulse's end, not an identified normal
task write. Repeated near110ms cadence continues, with no gap above115.002ms.
The two reported out-of-band intervals are9.817ms and8us around that extra pulse.

The pinned witness source permits normal task-driven transitions only after
100000us; an8us pulse is not a valid ordinary witness toggle. An electrical,
probe/reference or acquisition anomaly remains possible; the packed samples
do not establish a real MCU software write, supply dip or internal bit flip.
There is no diagnostic reset output or long progress loss accompanying it.

Opening waveform SHA256:
`144c8db17e8385e8566c09b6ae3a8a96f99338a94cfc4e0ec8212603b567f08d`.

## Conclusion and next discriminator

The opening-associated EN sag appears in both failed normal-image and this
successful diagnostic-image evidence. Its presence alone therefore does not
predict handshake failure. This is one successful historical-image trial, not
proof that instrumentation fixes the fault or that source differences cause
it; no same-starting-state repeated A/B campaign was run. The prior retained
failed state was not mistaken for a fresh healthy-to-failed transition.

No more physical actions in this sequence. Current gateway remains diagnostic
app42d26756, ECU unchanged, scope frozen, ports free. Next useful electrical
discriminator is supply/reference observation alongside digital EN/GPIO26, or
direct bridge DTR/RTS observation. Either requires a newly scoped probe/setup
change and authorization, not an identical reopen or speculative watchdog fix.
Mac USB packet capture remains blocked by the missing exposed backend; no
viewer installation, driver/security change or SIP disable was performed.
