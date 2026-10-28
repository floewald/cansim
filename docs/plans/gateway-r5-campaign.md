# R5 bounded receive-only campaign preparation

Outcome: prepare an opt-in campaign that makes repeated bounded gateway-only
receive sessions for up to one hour, stops at first uncertain/failing session
or missing evidence, and retains original artifacts without retrying a fault.
Hardware is not accessed by tests, imports, help or preparation. No Arm,
motor target, ECU access, flash, reset, automatic recovery or fault clearing.

Acceptance: (1) each session explicitly selects schema 2, preserving the same
port for any eligible failure query; no schema 1 downgrade; (2) create-new
per-attempt evidence and a monotonic campaign receipt report the first failure
and no subsequent opens; (3) no frames/heartbeat evidence, timeouts, partial or
truncated analyser data, unexpected exit and uncertain process ownership are
failure/inconclusive, never a healthy pass; (4) cap runtime, attempt count,
capture size and per-attempt duration, refuse reused destinations, missing
ownership checks and unsafe scope before opening; (5) fake-process and actual
producer/consumer composition tests exercise clean and invalid near misses.

Do not claim normal stop, successful writes or an idle protocol state prove a
continuously running MCU or absence of a silent gateway. Correlate digital
GPIO26 heartbeat with the same per-attempt capture, and require complete
capture. High GPIO32 assertion or missing/invalid heartbeats stop the campaign;
one healthy GPIO32 level does not test its fault path. GPIO33 evidence is a
secondary driver marker, not a watchdog diagnosis. Original waveform and raw
serial are local only. Cross-clock ordering is not inferred. Hard wall-time
bounds cannot be claimed for uninterruptible OS I/O; ambiguous ownership stops.
Incomplete waveform like the observed flash capture must never pass.

AI/API impact: no product capability change; this explicit HIL-only diagnostic
script has structured machine-readable receipts and retains the same physical
authority boundary. The flag does not replace fresh operator permission.

Hardware acceptance, reset-retention behavior and historical root cause are
unproven; no hour-long campaign is authorized by a successful offline test.

## Offline verification and pilot boundary

The R5 same-owner helper explicitly selects schema2 and returns the retained
restart report without downgrading; synthetic actual-runtime fault composition
preserves the original Failed receipt and inhibits query after uncertain I/O.
Python tests cover first-failure stop, an early successful capture exit, partial
samples, missing heartbeat, asserted failure marker, swapped channel metadata,
missing raw records, stale frames and capture preservation after helper failure.
The actual Rust summary and serial exporter feed the Python verifier in a
synthetic composition; a full-size fake-child pair exercises waveform and
receipt validation. Existing real passive R5 waveform independently reopens
and meets heartbeat/failure-marker checks. A targeted review passed after
adding these cases. The physical pilot, actual fault assertion, live R5 query,
long-run capture/drop behavior and root cause remain unverified.

Segments leave gaps. GPIO-only failures are detected after serial ownership is
released and cannot trigger a same-open query. A capture exit while the host is
active is recorded but does not forcibly cancel the host; no further attempt is
admitted. One hour is a planned admission window, not a hard OS/export deadline.
Any separately authorized pilot must first confirm the complete current bench,
identity, firmware receipt, serial ownership and independent servo power OFF.

Final offline checks: 34 HIL-host Python tests, standalone Rust all-target
tests, strict standalone clippy, and `cargo xtask check` pass; the existing
R5 passive waveform also verifies offline. An earlier full-core run failed
`failed_background_advance_returns_partial_original_owner_and_unclean_prefix`
in an unrelated virtual-workspace suite; its isolated rerun and a subsequent
complete full-core run passed. This is not proof that the intermittent test
failure is resolved. No physical port, capture or command was opened here.
