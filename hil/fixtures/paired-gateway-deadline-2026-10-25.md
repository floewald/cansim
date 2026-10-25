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
