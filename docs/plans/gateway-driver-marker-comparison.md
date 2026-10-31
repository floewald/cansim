# Gateway GPIO33 marker comparison

Compare the full RTC/panic UART baseline `d86dacf` to a full RTC/panic UART
image that omits driver entry/return GPIO33 toggles. Initialization still drives
the configured marker low. GPIO32 failure marker, GPIO26 witness, UART capture,
routine RTC publication, host protocol and watchdog settings remain enabled.
GPIO33 is no longer evidence of a driver-call interval. Any boot/reset transient
on D4 must not be mistaken for proof that call-boundary toggles are enabled.
Compiler layout and timing may still change; this is not a controlled proof of
the historical watchdog cause. Preserve all waveform and byte evidence.

Acceptance: explicit build/profile/manifest selection rejects near misses;
identical UART and GPIO26/GPIO32 checks remain mandatory; capture D4 high-sample
counts and stop the marker-off run if any D4 sample is high. This conservative
whole-segment rule may stop on boot/reset transients or noise, not just driver
toggles. Low D4 alone cannot prove probe connection or deployed image identity.
Verify full SDK config against the console-on baseline and review the
change before any separately preflighted physical run. Record segment counts,
heartbeat edge counts and sample-rate/time bounds for baseline and comparison.
One-way sequential runs do not rule out changing bench conditions or prove
causality; do not claim a measured watchdog fix from a negative campaign.

Targeted review identified the risk of incorrectly passing an active D4;
static-high and single-high-sample near-miss regressions require refusal.
Closure review passed. If D4 is high, the raw waveform is preserved but the
automatic TX decoder is not run; inspect the saved waveform offline instead.

AI/API impact: no product capability change; host CLI evidence remains
structured and physical authority unchanged. The external analyser, recorded
UART and RTC still have capture, timing and retention limitations.
