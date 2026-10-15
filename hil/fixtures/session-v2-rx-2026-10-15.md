# Session-v2 first receive HIL — 2026-10-15

Result: **PASS**, one gateway-only flash and one five-second receive attempt.
No retries, ECU access, Arm/target or analyser acquisition. This is physical
bench metadata; original bytes remain local, not a committed golden trace.

## Scope and preflight

The operator explicitly approved the preceding request: prepare/flash only
gateway `/dev/cu.usbserial-0001`, leave ECU `/dev/cu.usbserial-6` unchanged,
then perform one five-second receive test. Bench unchanged/connected: isolated
Classic CAN 500000 bit/s, two terminated SN65HVD230 modules and shared ground;
servo disconnected. Gateway CTX is GPIO21, CRX GPIO22. Both cu/tty port aliases
were unowned before flash, before capture and after completion. No owner was
terminated and no fault latch bypassed.

Source: main `0d2d9c462a194d4a48b3bf66cc562d18c6c4063a` (PR #37), matching
host and gateway built from a tracked-clean managed checkout. Pinned ESP-IDF
revision `b774170ff46c393eeb5e495ea37936038d3f4f4f` (v5.5.5).
The explicit `session-v2-rx` profile has no application CAN command path and
uses normal-mode ACK-only observation with zero application TX queue slots.

## Build and image identity

The clean checkout exposed a packaging gap: `sdkconfig.defaults` is missing
because the broad `sdkconfig*` ignore also hides baseline defaults. That initial
compile stopped before device access. The existing local defaults were copied
exactly into the build checkout: ESP32 target, FreeRTOS 1000 Hz. Tracked source
and profile were not changed; the clean-source guard was not bypassed.
The successful build stamped its source-bound manifest before flash, and the
flashing tool verified all three image regions. The same baseline-defaults
file hash was checked in both checkouts.

| Input / artifact | SHA-256 |
| --- | --- |
| Baseline SDK defaults | `1ac64f587ebfc0ac672551c8dde4b2682a8c241633d5b7a941cabaa71347e99a` |
| Observed gateway board configuration | `bd08ad12e075bbf28e57d36ab115c09a0bffc136b308bcdcdb3d7d26fabe76cc` |
| Gateway application image | `06394c7e539e3f4c726172752c16c89fcd7c2ab6d64d665524787d27171a6dea` |
| Bootloader image | `1be09acd764d0f774eeaa61a88084ff6e75aa63ee9c88113e7a079c76a16ba10` |
| Partition image | `7f00b6c042a89b15b0cac534f82ed988caf29278ff5700b0c511eb1b5bb7c820` |
| Matching host executable | `8e7131b72f34bdce538bbaff15946c08bae8b04c50b55ad727323e9aabca65eb` |

Local originals, build/flash logs, exact inputs and images are under
`hil/artifacts/session-v2-rx-grzU38/`. Do not publish them by adding an ignore
exception. The baseline-defaults tracking gap remains a separate reproducibility
item; a clean clone is not self-contained without that preparation today.

## Observed lifecycle

The [procedure](../docs/session-v2-rx-cli.md) ran the matching binary with the
explicit gateway port, isolated/servo-disconnected flags, five seconds and a
new diagnostics file. Build, flash and the host attempt each exited with status 0.

| Boundary | Observed evidence |
| --- | --- |
| Discover 1 → Report | Boot `14535227576033845784`, configuration 1, capture epoch 0, Idle, Classic CAN 500000 bit/s. |
| Start 99 → Ready | Same boot/configuration, epoch 1, fresh host nonce, next sequence 0, software device boundary time 22254646 µs. |
| Current CAN | 60 standard Classic data frames: 50 `0x101` status and 10 `0x102` heartbeat; sequences 0–59 contiguous, no admitted concern. |
| Device observation span | First 22344237 µs, last 27244237 µs, span 4900000 µs. These are software receive timestamps, not hardware bus-edge times. |
| Stop 100 → Stopped | Clean, next sequence 60; host state Stopped and Stop confirmed. |
| Receipt / original I/O | First fault None, omitted records/bytes 0/0; 463 diagnostic events, 5590 retained bytes, truncation None, export finished. |

There were exactly three locally accepted control writes—Discover, Start,
Stop—without retry. Raw reads, offered writes/results and admission receipts
remain distinct inside `host.diag`; it is not `physical-stream-v1` or canonical
v2 recording. Post-run cu/tty ownership checks found no reader remaining.

Original log SHA-256:
`39d57f96875905b5b00ed525075aed631e9e95790fe8b84ff24d5a9bf08c54a9`.
Original diagnostic SHA-256:
`e1e3f91c37d65de5e7ec4d7178ed2834ca584289ffedbe10f129082cfdbc42be`.

## Restoration and non-claims

Gateway remains on **session-v2-rx**. It cannot serve the existing v1 desktop
or guarded H2 demo. ECU firmware/power and analyser are unchanged; no servo is
attached. No automatic firmware restoration, extra reset or second capture ran.
Restoration or another attempt needs its own approved procedure.

This establishes one clean first receive session after flashing, with a reported
sequence floor and clean Stop. It does **not** establish same-boot replacement,
power-on/USB timing, independent analyser agreement, all bus traffic, generic
fault recovery, historical malformed-byte root cause, sustained load, guarded
TX, motor/servo motion, native UI or canonical/indefinite recording.
No new runtime failure was observed, so no speculative repair or new fake
regression was added. Existing actual-C composition regressions remain the
software baseline. Next: separately approved same-boot fresh-host test; v2
recording and guarded desktop/control migration remain distinct later work.
