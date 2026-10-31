# Gateway CAN failure and watchdog: working diagnosis

Status: investigation, not a fix or an approved change to actuator authority.
Original bench evidence remains local in
`hil/artifacts/no-driver-marker-ab-3af2457-20261031/attempt-0054/` and its
run receipt. The earlier watchdog evidence is a different capture described in
`current-work.md`. Hardware must not be reopened or reset merely from this plan.

## What is established

- In the marker-off campaign, the pilot and 53 attempts passed; attempt 54
  reported `Failed` with a same-owner first-fault response: stage Alerts,
  `CanAlert`, mask `0x204` (ESP-IDF RX_DATA and BUS_ERROR), zero surfaced
  application frames. Alert bits are a bitmask, not a count of errors. The
  controller status/counters were unavailable, so controller state and
  whether the controller could still communicate are unknown.
- The guarded Rust gateway treats any enabled BUS_ERROR as an unsafe source
  event. Once failure is latched it disables its GPIO26 witness and stops
  normal CAN receive/dispatch, but the loop continues and the diagnostic UART
  path can still respond. A stopped heartbeat here is not evidence of a CPU
  hang. Other components and the ECU are not proved stopped. In-flight or
  already accepted commands and physical actuator state remain separate facts.
- The saved 2 MHz logic capture gives a shared sample-clock ordering. The CAN
  RX decoder flags an ACK-delimiter/EOF anomaly during a frame; EN falls to the
  analyser's digital-low level during the same frame. GPIO32 failure marker
  rises at 2.251054 s, after the 2.2458805 s EN digital transition. The first
  decoded host-to-gateway UART byte starts at sample 4648498 = 2.324249 s,
  73.195 ms after the marker. This is the first *decoded* byte in that
  capture, not proof of the host API call or control-line timing. At only four
  samples per CAN bit the decoder output is an interpretation, not a physical
  diagnosis or independent proof of the receiver's exact error category.
- Subsequent offline inspection of the same 2 MHz raw samples found D3 RX
  first low at sample 4492119, where the decoder labels the invalid ACK
  delimiter; D2 (configured gateway TX GPIO21) went low at sample 4492123 and
  remained low for 24 samples = 12 us, six nominal 500 kbit/s bit times. With
  the stated channel mapping this is consistent with a controller-generated
  active error flag following the RX anomaly. It is not proof of the flag's
  interpretation, what caused the bad frame, or the direction of the EN/CAN
  relationship. Probe mapping and low-level transceiver behavior remain
  assumptions; the analyser measures logic pins, not analog CAN-H/CAN-L.
- Opening the port and these events occurred in the same bounded attempt. The
  event precedes the first decoded protocol request, so that request cannot
  explain the earlier marker under the observed channel mapping. Whether the
  OS port opening, USB-UART DTR/RTS/reset circuit, coincident CAN traffic,
  power/ground coupling, probe loading or another cause produced the event is
  unproven. Digital EN does not reveal analog minimum or reset acceptance.
- The failed capture contained no recognized UART reset/panic signature; that
  is not proof no reset occurred. The separate earlier capture did report
  `TG1WDT_SYS_RESET` and later `RTCWDT_RTC_RESET`. These are distinct observed
  manifestations; independence or a shared cause is not established.
- Read-only reanalysis of the first 3.5 s of the same channel D5 in the two
  immediately preceding passing attempts found digital-low intervals of about
  94 us (52) and 89 us (53); attempt54's interval was about 99 us. Thus a
  similar digital-threshold observation occurred on two successful openings,
  so that observation alone is insufficient to predict the CAN failure. These
  durations are not analog voltage measurements, and two successful cases do
  not rule out EN as a contributor.

## Policy to investigate, not yet implemented

The SDK describes BUS_ERROR as an error observation distinct from error-passive
and bus-off; this alert alone is not proof of a broken bus. The controller may
remain usable after a transient. Propose a reviewed health model with raw alert
and loss accounting, separate receive/observation health and control authority,
and thresholds informed by explicit requirements. Distinguish a transient error,
repeated errors, error-passive, bus-off, queue overflow/data loss, controller
reset and uncertain in-flight transmit. Record timestamps, counter availability
and provenance without interpreting an alert bit as exactly one error. Never
silently drop evidence or claim complete traffic after loss.

The decision to inhibit or revoke actuator commands must remain conservative:
do not automatically retry, re-arm or replay an uncertain command, and do not
claim Disarm/connection loss physically stops an actuator. Hardware recovery
must not be coupled to new control permission. This section is a proposal, not
an authorization to weaken the current latch or a claim of safe recovery.

## Watchdog relationship and discriminating next steps

A CAN-related interrupt storm, driver lock, prolonged critical section, or
task starvation could in principle contribute to a watchdog timeout, but no
captured evidence establishes any of them for the earlier reset. The ESP-IDF
interrupt watchdog is fed by tick interrupts; the task watchdog has a different
monitoring mechanism. Current gateway fault handling normally yields via a
1 ms delay, but that does not prove the SDK, interrupts or other core could not
stall in some other scenario. Do not equate a stopped witness with a watchdog.

1. Offline: compare saved RX/TX CAN waveforms, EN and both UART directions
   around the failed and adjacent successful openings, on their common
   analyser clock; record channel mappings, decoder and resolution limits.
   Do not infer electrical CAN-H/CAN-L levels from logic signals.
2. Offline: define policy tests for transient BUS_ERROR with valid later RX,
   multiple errors, error-passive, bus-off, overflow, controller reset and
   in-flight command uncertainty. Include unchanged diagnostic and first-fault
   paths, loss visibility, and no accidental arm/replay. A synthetic test is
   not a physical root-cause proof.
3. Only after a separate controlled HIL preflight: choose a discriminating
   measurement of host control-line/open timing and/or analog EN plus CAN
   electrical health. Record observer loading and distinguish serial-open,
   first request, reset, and controller events. Do not measure resistance on
   a powered bus. Do not replay a fault or disturb wiring without approval.
4. Preserve distinct watchdog evidence and collect reset reason, raw console,
   marker and controller health with explicit time provenance if it recurs.
   The old attempt to sample CAN status before fault latching could itself
   wedge and hide the first fault; do not reintroduce that path blindly.

References: [ESP-IDF v5.5 ESP32 TWAI guide](https://docs.espressif.com/projects/esp-idf/en/release-v5.5/esp32/api-reference/peripherals/twai.html),
[ESP-IDF v5.5 ESP32 watchdog guide](https://docs.espressif.com/projects/esp-idf/en/release-v5.5/esp32/api-reference/system/wdts.html).
AI/API impact: diagnosis/documentation only; no product capability or physical
permission is changed. Next policy implementation must expose structured
health/loss evidence through the shared API as well as the UI.
