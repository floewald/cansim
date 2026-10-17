# Native guarded-v2 paired diagnostic — 2026-10-17

Result: **discovery timeout reproduced; UART alignment inconclusive**.
One approved native Connect and one bounded analyser capture. No second
Connect, explicit reset, flash, Arm, target, Disarm or ECU serial access.
This is a metadata-only run receipt, not a promoted raw fixture or repair.

## Authorization, build and ownership

The operator confirmed the HIL bench unchanged and approved the proposed single
diagnostic attempt: gateway `/dev/cu.usbserial-0001`, ECU `/dev/cu.usbserial-6`,
isolated Classic CAN 500000 bit/s, existing termination/shared ground, absent
servo and existing gateway analyser probes. Both cu/tty aliases were unowned
before and after. No serial owner was terminated. No PulseView/capture process
was running; targeted FX2 discovery found one eight-channel Saleae Logic.

Clean main `16515796d022610426e28c029e5892bdf37443de` (PR #75), reference
Node 24.21.0/npm 11.19.0, offline/locked debug app build. Build exited zero;
log `/tmp/cansim-native-diag-hil-build.log`. The previous app showed a closed
historical attempt before normal Quit; the newly launched process displayed
the diagnostic checkbox. Bundle executable SHA-256:
`d246cec59e276a0e99879746e5763dcf789cdc62d10ff201709cbf6af409f4da`.
No firmware was rebuilt/flashed. Current firmware identity was not obtained
because discovery failed; the earlier guarded-v2 deployment is historical.

## Single attempt and original evidence

In native `tauri://localhost` Operate, explicitly selected gateway `0001`,
confirmed both preflight boxes, enabled optional traffic recording and bounded
serial diagnostics, then clicked Connect once after analyser acquisition began.
UI reported the reply deadline, closed source, no control and exported
diagnostics. No positive Read/Ready/CAN/chart sample or audit creation occurred.
The optional trace acknowledged all three submitted records but is incomplete.

Original app directory:
`/Users/florianewald/Library/Application Support/io.github.floewald.cansim/recordings/guarded-v2-72bf2738debbd33cd0c19f66d0ac0166/`.
Ignored evidence copies and analyser originals:
`hil/artifacts/native-guarded-v2-paired-evQpfO/`.

| Evidence | Observation |
| --- | --- |
| `serial.diag` | Exported, 35 events/48 retained bytes, no truncation: 3 locally accepted 16-byte Discover writes, 3 successful flushes, 29 TimedOut reads, no positive read. |
| Host write start | 32, 525121, 1051130 host-monotonic µs from observer creation; identical request bytes. Local write/flush is not gateway receipt. |
| `capture.csrs` + pending marker | Offline inspector independently verifies 3 Discover records, Incomplete, no terminal summary. Exit 1 deliberately refuses a finalized claim. |
| `waveform.sr` | FX2 capture exited 0, 60 million samples at 2 MHz = 30 seconds. Raw unit size 1 byte/all 8 physical bits; D0/D1 enabled/labelled, not compacted into another bit order. |
| Raw D0 / assigned gateway TX0 | Constant low for the whole capture: 0 transitions. |
| Raw D1 / assigned gateway RX0 | Constant high for the whole capture: 0 transitions. |
| Other raw bits | D2: 15122 transitions; D3: 15842. Other bits constant. This is not proof of correct UART contacts or complete CAN capture. |
| Offline UART | Existing 115200/8N1, non-inverted decoder yields zero bytes on D0 and D1. No request pattern exists to align host and analyser clocks. |

The analyser log contains normal completed transfers/end and no reported
overflow/device-loss error. That does not independently prove physical sample
completeness, pin contact, voltage margins or correct board assignment.

Fresh-context read-only review confirmed the FX2/srzip channel mapping and
independently decoded retained D2/D3 at 500000 bit/s: each has 300 `0x101` and
60 `0x102` identifier/EOF annotations. D3 has 360 ACK annotations; D2 NACK
annotations are consistent with the historical ECU controller-TX point, where
the transmitter does not drive the receiver's ACK. These are **CAN-shaped
observations**, not validated complete frames: the installed decoder's CRC
validator is unimplemented and this capture has only four samples per CAN bit.
This supports checking the UART probe points next, not a claim that Cansim
received CAN, the actual UART contacts are correct or the bus is fully verified.

| Original | SHA-256 |
| --- | --- |
| `serial.diag` | `a05a4d117fefa753a3af9dd8715b7c786a2949173144e3ca4928e29084b0b183` |
| `waveform.sr` | `58b8e8972709c90b2e24b390e32ea90ecd4586ea72e7569dcb0b6ce0b3f9f21f` |
| `capture.csrs` | `96ef2107ee2da8b683cd3848fbc2c76fe7ea703677d10ca8efade8516283908f` |
| `capture.csrs.pending` | `ce1097ccd372a11f53d8532d1dd47e61cbe82ad8b907455ddf8909b706723cff` |

## Fault boundary and next decision

The UI invoked native setup and truthfully displayed its discovery failure and
exported observer receipt. No received bytes were available for a parser or
chart to discard. This is not evidence of a UI-rendering root cause.

| Hypothesis | Status / smallest next check |
| --- | --- |
| UI loses valid backend frames | Unsupported in this attempt: no backend positive reads or admitted frames. |
| UART probe contact/board/channel assignment differs | Open: inspect actual contacts and analyser header. Low assigned TX0 and absent request transitions make that a prerequisite to interpreting the waveform. |
| Correctly probed gateway TX0 is held low or gateway is not responding | Open: verify physical point and board state before attributing sampled low to the UART output. |
| Outbound USB/bridge path did not deliver requests | Open: constant assigned RX0 is insufficient without verified probes/alignment. |
| Reply loss, latency or runtime/profile mismatch | Open: no verified UART reply or live profile report distinguishes them. |

No speculative timeout, parser, reset-line or firmware change is justified.
No new runtime regression is claimed: the existing silent-peer native test
covers the observed host failure shape, not its physical cause. Original raw
evidence remains private/ignored; any future promoted fixture needs approval.
First inspect probe contacts/labels and endpoint/board mapping, without another
Connect or moving powered wiring. Any later capture/reset/open needs a fresh
named experiment and current preflight. Existing application defaults and
guardrails remain unchanged. The source and analyser are released; native UI
stays open on its historical failed attempt.

Documentation acceptance: preserve exact source/limits/observations, separate
unproven physical attribution, link the current-work pointer, validate Markdown
and diff only. Do not rerun unchanged software suites or retry hardware merely
to publish this receipt.

## Separately approved follow-up after ECU CTX reseat

The operator found a loose ECU CTX cable, reseated it and explicitly approved
one further paired Connect with the same roles/wiring and absent servo. This
is a changed bench condition, not an unchanged retry. Clean source `0621f8a`
differs from the prior app build only in receipt docs; the running executable
SHA-256 above was checked unchanged. No rebuild, reflash, intentional reset,
ECU serial open, Arm/target/Disarm or additional Connect occurred. Both serial
aliases and analyser were unowned before and after.

Original app directory:
`/Users/florianewald/Library/Application Support/io.github.floewald.cansim/recordings/guarded-v2-58d9d7d2a75a5269b913033fd0019a75/`.
Ignored evidence copies and original waveform/log:
`hil/artifacts/native-guarded-v2-ctx-reseat-3WyvJ9/`.

| Evidence | Post-reseat observation |
| --- | --- |
| Native outcome | No Ready/control. `required evidence retention exhausted; optional prefix close: recording queue full or unavailable`, not the previous silent discovery timeout. |
| Original I/O | 1 locally accepted 16-byte Discover write/flush; retained 255 positive reads of 256 bytes each. 257 diagnostic events, 65296 total retained bytes; ByteLimit truncation at 331195 host µs. No complete-input claim. |
| Retained read content | 65280 bytes, exactly repeating the 28-byte text `is latched off until reset` followed by CR/LF. No valid discovery reply was admitted. |
| Timing | Reads span 2379..329874 host µs. That byte quantity needs at least 5.67 s at 115200/8N1, so wrapper read times cannot be treated as the wire-emission interval. |
| Source/recording receipt | 1027 original records observed, omissions 1 record/256 bytes. Optional trace submitted 257/acknowledged 1 and queue-full failure; offline reader verifies only 1 Discover record as Incomplete (expected exit 1). No required audit creation. |
| Analyser | Exit 0, 60 million samples/2 MHz/30 s, D0–D3 enabled; all eight raw bits high throughout, zero transitions, no D0/D1 UART bytes or clock alignment. |

Fresh-context read-only analysis found the suffix in the ECU's full bus-off
[log message](../firmware/h1-motor-ecu/main/app_main.c), but no code intentionally
emits only that suffix repeatedly. The native bridge, guarded adapter and
diagnostic wrapper delegate OS reads; no application replay defect was
demonstrated. The observed text does **not** prove board identity, current
bus-off state, firmware version, fresh UART delivery or the loose cable's cause.
The all-high waveform cannot distinguish these hypotheses. Do not label this
UI rendering, gateway, bridge or ECU root cause.

| Original | SHA-256 |
| --- | --- |
| `serial.diag` | `a1ef5400b6a27df85d60ca178a6ee2315daa0feefc12d4b5660ec8611739ca7b` |
| `waveform.sr` | `c751b065691257fdc443a1fe9e4b1d1f8d28175c484a671642468762779db663` |
| `capture.csrs` | `68f18a499935ab04c32205fc7793c7ce23dba96eeca4cabb853c9997a4b5f3f8` |

Next: operator inspection of physical board/USB endpoint mapping and analyser
lead/reference continuity. Preserve reported latches; no reset, repeat Connect,
port swap or speculative firmware/code repair. A future synthetic regression
may cover unrelated text flooding discovery with independent recording failure;
this diagnosis does not authorize that implementation or raw-fixture promotion.
Originals remain local. The app retains the failed attempt; all resources are
released. Validate this docs-only follow-up with Markdown/diff, not unchanged
full suites or another hardware run.
