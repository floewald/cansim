# EN / ECU-TX phase evidence — offline checkpoint

Goal: quantify where an observed digital EN-low interval falls relative to
the ECU-TX digital-low samples, using the analyser's shared sample clock.
Distinguish overlap, nearest previous/next low sample, and missing/censored
evidence. This prepares an exposure classification for a possible later
controlled experiment; it does not schedule or open a port, identify a CAN
frame, measure analog voltage, assert reset, or change firmware policy.

Acceptance: retain existing strict capture metadata and prefix checks; classify
fully covered, overlapping, absent-neighbour and boundary cases in synthetic
tests; reproduce selected prior HIL numbers without committing raw captures.
Times use integer half-microsecond samples at 2 MHz, never a host-clock anchor.
Independent targeted review: risk is a missing/censored neighbour being
misreported as evidence of an idle period or a host-controlled phase. Stop the
review when that risk is addressed. No physical run is authorized here.

| Claim | Evidence | Near miss | Unproven |
| --- | --- | --- | --- |
| Exposure and distances describe observed samples | Synthetic tests and original saved prefix | Missing prior/next, bad metadata, truncated data | Whole CAN frame, causality, analog thresholds |
| Capture ingestion preserves original boundary | Reuse existing metadata/chunk/prefix checks | Wrong D4 channel metadata, incomplete prefix | Physical probe identity or remainder of capture |

AI/API impact: no product capability change; this is a bounded local offline
diagnostic. No new physical authority, output, or API is added.

## Result and next boundary

Code inspection: `physical::run` configures the ESP-IDF CAN driver for 500k,
starts it at firmware startup and only then enters its processing loop. A
later host capture start does not itself start the CAN driver. The normal-mode
controller can acknowledge/error-signal while receiving, independently of
application-command authorization. The gateway currently maps BUS_ERROR and
several more severe alerts to Source failure without distinguishing a single
reported transient from bus-off; this is existing policy, not a diagnosis.
Per [ESP32 technical reference, TWAI operation mode](https://documentation.espressif.com/esp32_technical_reference_manual_en.pdf),
the controller waits for 11 consecutive recessive bits after leaving reset mode
before it can fully participate. This hardware synchronization is intended to
permit joining an active bus; it does not prove an absent ACK is harmless or
show whether a reset occurred in this incident. A lone ECU can have no other
ready acknowledger during a gateway reset. CAN error observation, command
authority, missing frames, watchdog and electrical root cause remain separate.

`python3 hil/host/analyser_phase.py --d4-role ecu-txd /path/to/waveform.sr`
requires an explicit D4 role declaration; sigrok metadata proves channel number,
not physical wiring. It reports full-interval counts and start as null when
left-censored, retaining separately labelled observed-suffix counts. Missing
neighbour distances are null. Output keeps samples, not inferred frame times.
Existing prefix-reader tests and phase tests cover strict channel metadata,
incomplete prefix, overlap, missing neighbours, left censoring and omitted
declaration. Targeted review identified and closed both censored-suffix and
wrong-role interpretation risks. All 58 host tests pass. No physical operation
was performed in this checkpoint. The wider `cargo xtask check` failed in the
unrelated automation test `active_storage_job_keeps_socket_inspection_revocation_and_maximum_page_bounded`
with a desktop read timeout; one focused rerun passed. The broad gate remains
failed, not a pass or evidence of a gateway fix.

The tool reanalysed all 221 accepted ECU-TXD captures: none contained D4 or D3
low samples during the first qualifying D5 low. All selected intervals were
uncensored with observed prior and next D4-low samples. The nearest preceding
low was 522 samples (261 us) before EN-low start in follow-up attempt54; the
nearest following low was 1345 samples (672.5 us) after EN-low end in
attempt31. These are nearest digital-low samples, not verified frame edges or
entire-frame exposure. Other EN dips, high bits within a frame, physical probe
identity, analog levels and events outside the bounded prefix remain unknown.

An independent design review found the existing live sigrok stream/log
readiness buffered and without host-to-analyser clock synchronization. Host
delays cannot currently guarantee an ECU frame phase, and observer Popen time
is not the actual port-open time. A valid next experiment must first measure
what its timing mechanism achieves on the analyser clock, explicitly report
exposed/unexposed/unknown outcomes, preserve the raw waveform and first fault,
and retain the no-retry and physical authority rules. A randomized host delay
is phase variation, not phase targeting; a live predictor would need separately
validated buffering/clock-error bounds. No firmware/control policy change or
new hardware action follows from these offline results.
