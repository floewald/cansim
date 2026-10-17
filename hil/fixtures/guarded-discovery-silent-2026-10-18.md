# Silent discovery — original host diagnostic fixture

Class: small Cansim-owned physical bench evidence, promoted with explicit user
approval on 2026-10-18. [The diagnostic file](guarded-discovery-silent-2026-10-18.diag)
is an exact copy, not a synthesized gateway failure or CAN recording.

Original SHA-256:
`53395ffd6e3af925c78f8096086b5448551ee8d5d8de8cc5f145c2f9b699a458`.
Source: `hil/artifacts/native-guarded-v2-rewired-paired-Tpwgjr/serial.diag`.
Revision/topology, application build hash, role/port confirmation and analyser
mapping are in the [paired run receipt](rewired-discovery-analysis-2026-10-18.md).
Isolated Classic CAN 500000 bit/s; gateway UART0 115200/8N1, servo disconnected.
Times are host-monotonic microseconds from wrapper creation, not device clocks.

Expected facts: three accepted identical 16-byte Discover writes, three
successful flushes, 29 timeout reads and no positive received bytes. The
analyser independently observed these requests at assigned RX0 and no TX0
reply. Its large waveform stays local/ignored; it is not copied into Git.

Replay uses the real guarded serial adapter and application receive owner with
fake external I/O and a supplied clock. Call ordering/bytes and recorded read
durations are preserved; unsampled scheduling gaps are not reconstructed as
physical timing. Expect a bounded discovery deadline, no Start/Ready/control,
retained writes and no confirmed Stop. This is host-symptom regression evidence,
not proof of the gateway's live latch, firmware identity or original trigger.

The separate C fault-injection test exercises a known source-failure mechanism;
its generated Failed-report bytes are synthetic provider output, not added to
this original capture. Do not combine those provenance classes.
