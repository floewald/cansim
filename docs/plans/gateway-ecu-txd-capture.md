# ECU TXD attribution capture — preparation

The captured gateway RX waveform suggests a missing ACK followed by a CAN
error flag, but the ECU transmitter was not probed. This slice prepares a
separately identified analyser mapping: D4 = ECU CAN TXD, D2 = gateway CAN
TXD, D3 = gateway CAN RXD, D5 = gateway EN, D6 = gateway witness, D7 =
gateway failure marker. D0/D1 remain gateway UART. D4 has previously meant
gateway GPIO33, so the operator must explicitly select the new mapping; a
recorded mapping must never be inferred from software or old wiring.
The controller remains in normal mode: receive-only means no application CAN
commands, not electrically passive; it can acknowledge or send error flags.

Keep the existing source-bound GPIO33-marker-off firmware and safety policy;
this is an observer change, not a bus-error recovery or watchdog fix. Count
D4 high samples and edges on the complete original segment; a stationary D4
must fail a healthy-attempt check. Activity alone does not establish correct
probe identity, correct connection, analog bus voltage, CRC validity or source
of any specific error. A failed opening still preserves the full waveform and
first-fault bytes; do not retry automatically, clear a fault or infer reset.

Offline acceptance: original GPIO33 mapping remains the default and its high
refusal is unchanged; the explicitly selected ECU TXD mapping requires the
marker-off profile, correctly records its role, rejects missing/stationary D4,
and keeps existing heartbeat/failure/UART/serial checks. Test chunk-boundary
edges and contradictory profile/mapping combinations. A new physical run
requires separately confirmed power-off wiring, current port ownership,
servo-off state, isolated bus and authorization. No manipulation or flash is
authorized by this plan. AI/API impact: diagnostic CLI only, no product API or
physical permission change.

Focused fake-process composition tests verify role-neutral result labels,
default/alternate mapping, D4 activity, chunk-boundary edges and unchanged
UART reset rejection. A targeted review found and closed a risk that ECU TXD
samples might be mislabeled as GPIO33 marker evidence. Activity is not probe
identity, and the actual wiring, new channel and physical behavior are untested.
