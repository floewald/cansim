# Finite background RX-v2 recording HIL — 2026-10-16

Result: **PASS on the first attempt**. One authorized five-second receive →
record → offline-reopen run. Metadata receipt only; original physical bytes
remain ignored/local, not a new committed simulation/golden fixture.

## Scope, source and preflight

After the one-run proposal, the operator freshly confirmed unchanged gateway
`/dev/cu.usbserial-0001`, ECU `/dev/cu.usbserial-6`, bench and disconnected
servo, then approved the attempt. Selected isolated Classic CAN 500000 bit/s,
two terminated transceivers/shared ground, RX-v2 gateway. Both cu/tty aliases
of both boards were unowned before and after. No owner was stopped. ECU serial,
logic analyser and actuator power were untouched. No Arm, motor/CAN command,
flash, deliberate reset, automatic retry or fault bypass.

Host source: clean `b6a93ac498b3e99f3bea6a44abaca254d563cd3e` (PR #47),
evidence branch `codex/session-v2-recording-hil` from synchronized main. Host-only
`cargo build --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline`
passed before access. Executable SHA-256:
`9b7cb0470581f70ac66939238fbba6644da827200b1f9843003ee9c21d729bb7`.

Gateway image was not rebuilt/reflashed/read back. Its identity is the prior
[verified RX-v2 flash](session-v2-rx-2026-10-15.md#build-and-image-identity)
plus the operator's unchanged-setup confirmation, not new cryptographic image
attestation. Report/Ready retained the same boot as the earlier two RX runs.
Existing v1 desktop/H2 remains incompatible with this gateway profile.

## Commands and acceptance

Executed the [finite receive recording procedure](../docs/session-v2-rx-cli.md#finite-receive-recording--separately-authorized)
once, using the built executable with explicit gateway port,
`--isolated-bench --servo-disconnected --seconds 5`, create-new diagnostics
and `--record` destinations. The host command and separate offline `--inspect`
both exited **0**. Local original directory:
`hil/artifacts/session-v2-recording-Ta2LG0/`.

| Claim | Observed evidence |
| --- | --- |
| Explicit fresh receive session | Discover 1 reports boot `14535227576033845784`, epoch 2, Stopped, 500000 bit/s. Start 99 → matching Ready epoch 3, configuration 1, next sequence floor 120. |
| Real CAN admitted | 61 standard Classic data frames, `AdapterBusCapture`: 51 status `0x101`, 10 heartbeat `0x102`; sequences 120–180 contiguous, no admitted concern. |
| Original clocks | Software device timestamps 42486482237–42491482237 µs, span 5000000 µs. Host receipt clocks remain separate; these are not bus-edge timestamps. |
| Capture Stop | Stop 100 → clean Stopped, next sequence 181. State Stopped, Stop confirmed, first fault None, omitted records/bytes 0/0. Exactly three locally accepted control writes; no request retry. |
| Recording | 465 submitted, 465 sink-acknowledged, finalized true. File size 22630 bytes; no pending marker remains. Counts are original/admission records, not 465 CAN frames. |
| Independent offline reopen | Source `LiveEsp32Gateway`, adapter 1/channel 0; Finalized, 465 records, 61 frames; same clean source receipt, no fault or omissions. |
| Original-I/O diagnostics | 454 events, 5679 retained bytes, truncation None, run-result Ok, export finished. Diagnostics are separate from the private recording. |

The 61 frames include the final returned in-flight observation ahead of Stopped;
the Stop boundary drains it rather than imposing a guessed fixed frame count.
This run verifies the finite real-source/background-storage/reopen path, not
every possible frame on the bus or exactly-once delivery beyond observed scope.

## Original artifact hashes

| Local artifact | SHA-256 |
| --- | --- |
| `host.log` | `d9641ad84edccd3e5f52015cc1f3393d3670e1ca80b6ef194a65390fa4684c1c` |
| `host.diag` | `503cc44e1a429cdefe49c480e27896b19331c311552330d70a5bee9972762ea3` |
| `receive.csrs` | `c39c42cd28e2ad94b549fc9946b60d759646859d4f3d9498f0ce2eaff1e6463a` |
| `inspect.log` | `4e16c732b9a5450b4840526f73c9fdb1a75879b9b7c51d9aa705bcc852d61771` |

## Restoration, limits and next action

Serial is released. Gateway remains RX-v2 and ECU unchanged; no firmware
restoration was attempted/needed. This receipt grants no further physical run.
No new fault was observed, so no speculative repair or artificial regression
was added. The existing suite includes virtual fixtures, actual-C composition
and approved hardware-recording-derived inputs; their provenance is distinct
from this newly measured result. New raw fixture promotion needs approval.

This is not native UI acceptance, guarded TX/audit, servo movement, active
takeover/fault recovery, analogue/independent-analyser agreement, physical FD,
representative load, indefinite storage, 48-hour soak or universal power-loss
durability. Historical malformed-byte root cause remains open. Next software
topic is the bounded chunk/index/rotation contract for long-running storage;
guarded audit/native integration and UI choices remain separate milestones.
Documentation/link/whitespace validation is sufficient for this metadata-only
receipt; unchanged 535-test runtime gate is not repeated.

Validation: `cargo xtask docs` passes for 190 Markdown files and
`git diff --check` passes. One read-only evidence reviewer independently checked
artifact/executable hashes, frame/record counts, exact sequence/timing span and
matching host/offline admission lines; PASS, no actionable findings. It opened
no hardware and performed no additional capture or runtime gate.
