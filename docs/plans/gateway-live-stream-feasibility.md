# Live analyser stream feasibility — passive checkpoint

Goal: measure host receipt sizes and times for a bounded sigrok binary stream,
without touching either ESP serial port or issuing CAN commands. Determine
whether the live-data path provides useful observations for later prediction.
Host receipt times are not analyser sample times: unknown buffering and clock
offset prevent claiming absolute acquisition-to-host latency or synchronised
CAN phase. Failure to observe a delay is not proof of real-time behavior.
The reader's timestamps are post-read host times; disk writes can backpressure
the source. It does not supervise a live sigrok process. The 15-second timeout
only bounds waiting for readable input, not disk open/write/close or upstream
termination. A live run is blocked pending explicit process supervision and
bounded cleanup; no physical trial is authorized by the stdin-only tool.
Partial failures preserve only the received bounded raw prefix; beyond-limit
bytes are explicitly discarded and no complete report is published. A report
path collision after a complete stream retains the new raw data but leaves the
existing report unchanged; it does not constitute a successful receipt.

Offline acceptance: deterministic tests for bounded byte counts, monotonic
receipt timestamps, incomplete data, and oversized/invalid chunks; a real
sigrok replay from a saved waveform verifies the external process boundary.
HIL acceptance, if separately preflighted: a single 2 MHz short passive stream
with existing operator-declared wiring and servo off, saved locally. No serial
open, reset, flash, policy change or application CAN command. Analyser-only
activity does not establish port-open timing or causality.

| Claim | Evidence / near miss | Still unproven |
| --- | --- | --- |
| Receipt data are bounded and internally ordered | synthetic valid, truncated, overrun, nonmonotonic tests | upstream buffer loss or actual acquisition latency |
| Real binary stream composition works | offline sigrok file replay | live timing, target phase or physical probe identity |

AI/API impact: no product capability change; this is a bounded local diagnostic
and adds no hardware authority. Targeted review risk: treating host receipt
latency/EOF as proof of sample freshness or full capture integrity.

Offline result: four focused tests pass. A replay of the previously saved
4,000,000-sample capture through the real sigrok binary output and the reader
completed with 4,000,000 bytes and 62 host read events. It replayed much faster
than acquisition, so these host timings say nothing about live capture. SHA256
of concatenated source chunks matched the replay raw bytes. Data
and report remain under `/tmp/cansim-stream-replay.e8YeOH/`; no ESP or analyser
device was opened. Review closed overflow, incomplete-report, observer-clock
and offline-scope findings. Live process supervision remains deliberately open.
