# Synthetic startup attachment regressions

Base: `90db47792a3eaad6a772de3bbea3489ae1f204cf`;
branch: `codex/startup-attachment-regressions`.
Parent: [evidence readiness](startup-evidence-readiness.md).

## Outcome and non-claims

Reproduce candidate mid-packet acquisition using the existing encoded serial
test stream. No new simulator, parser repair, authority change, firmware or
hardware action. Original bytes from the failed HIL run are still unavailable;
these scenarios cannot establish its historical cause. Tests for existing
behavior are expected to pass; no red-first defect repair is claimed.

| Claim | Evidence | Still unproven |
| --- | --- | --- |
| Partial packet acquisition can produce malformed COBS followed by valid evidence | Sweep all encoded attachment offsets with 1/7/256-byte reads; retain capability/status tail and errors | Original incident's rejected bytes and timing |
| Fault containment cannot be cleared by a later capability/status | Assert refused Arm and capability-only writes after a decoder fault | Live gateway firmware/authority |
| Clean boundary/fragmented input does not fabricate a framing error | Complete correlated capability/status with the same read schedules | Actual USB/UART reliability |
| Post-handshake damage remains blocked | Damaged encoded suffix after capability, retain valid successors but refuse Arm | Physical fault recovery or controller behavior |

Use deterministic supplied host times, no sleeps or new dependencies. One
targeted read-only review for assertion strength/provenance, then focused serial
tests, formatting, serial all-target lint, Markdown and diff checks. Product
code is unchanged, so do not repeat the unrelated whole workspace suite.

- [x] Synthetic scenarios and clean/post-handshake near misses.
- [x] Focused checks and targeted review PASS.
- [x] Committed verified slice; [PR #15](https://github.com/floewald/cansim/pull/15)
  ready for exact-head integration before bounded ingress implementation.
- [ ] Actual-byte capture, demonstrated repair and HIL repeat (separate slices).

Results: two new tests sweep every byte offset of the generated status packet
under 1/7/256-byte read schedules. Assertions retain exact capability/status
sequence order and fault position, refuse Arm specifically with
`ObservationFaultLatched`, and prove no control bytes were written after faults.
The clean fragmented counterpart actually encodes a correlated Arm request.
Both tests passed against unchanged production code; this is candidate-scenario
reproduction, not a red-first production repair or historical-cause proof.
Seven duplex contracts, existing serial/unit and four example guards pass;
serial all-target Clippy, formatting, docs (144 Markdown files) and diff pass.
One targeted reviewer independently ran both new tests and returned PASS.
No hardware opened; bounded ingress/request diagnostics remain the next slice.

Tested code `daf4338df189b69c9c82a0a88d038060fc002958`; later receipts are
Markdown only. Inspect actual PR/Git state: if merged, synchronize main and
start the bounded ingress slice from it; never recreate these tests or stack
work on this completed test branch.
