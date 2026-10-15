# Session-v2 receive CLI

This explicit opt-in tracer connects a single application-owned byte reader to
Discover → Start → Ready → CAN observations → Stop/Stopped. It has no Arm,
motor target or arbitrary CAN command. The existing desktop and legacy CLI
still use v1: they cannot operate the new profile. Do not flash it while another
tool depends on the current gateway image.

One approved gateway-only flash and five-second first session now have
[HIL evidence](../fixtures/session-v2-rx-2026-10-15.md): 60 real frames and
confirmed clean Stop. Its separately approved same-boot follow-up also passes:
epoch 1 → 2 with the preserved sequence floor 60 and clean Stop at 120.
That covers fresh-host-after-clean-Stop, not active takeover or guarded TX.

## Try without hardware

From the repository root:

```sh
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- --demo
```

This is visibly **synthetic**. Both request and response bytes come from the
actual portable C runtime's [fixture](../fixtures/session-v2-rx-cli.hex), not
from a second handwritten protocol. Expected result: one frame, Stopped,
`Stop confirmed=true`, no fault or omissions. No device is opened.

## Prepare the gateway image

The [guarded firmware tooling](../firmware/README.md) requires a clean tracked
checkout, pinned ESP-IDF and an ignored, observed gateway board configuration.
Preserve unrelated user edits; do not stash or bypass that guard to build an
image. A compile-only developer build from a dirty checkout is not a verified
flash manifest. Use a clean checkout of the selected reviewed revision for the
source-bound image.

Current preparation caveat: the repository's broad `sdkconfig*` ignore also
hides baseline `sdkconfig.defaults`. A clean checkout needs the existing
ESP32-target / FreeRTOS1000Hz defaults supplied explicitly; retain their hash
with the manifest as in the run receipt. Do not invent new defaults or silently
claim a self-contained clean-clone build. Fixing that packaging gap is separate.

```sh
hil/firmware/tools/h1ctl v2-rx-build --role gateway
```

The separate `build-session-v2-rx` directory and manifest bind this profile,
revision, local board configuration and every image hash. Normal physical,
H2 and fault-bench manifests cannot substitute for it. This image starts
normal-mode Classic CAN at 500000 bit/s with zero application TX queue slots:
controller ACK is possible, application CAN commands are not. UART is 115200,
8 data bits, no parity, one stop bit; app/bootloader logs are disabled.

## Selected HIL attempt — requires operator approval

Before flash or serial open, freshly confirm gateway/ECU role-to-port mapping,
isolated 500-kbit/s wiring, termination/shared ground, servo disconnected and
port ownership under the [safety rules](../../docs/safety/physical-bus-and-automation.md).
Do not stop another serial owner. USB enumeration alone is not role identity.
The ECU image does not need changing for this laptop/gateway protocol slice.

Only after approving the exact source-bound gateway image and action:

```sh
hil/firmware/tools/h1ctl v2-rx-flash --role gateway --port /dev/cu.usbserial-0001 --isolated-bench
```

For a separately approved five-second receive attempt, choose a new local
artifact directory, then run the following. The example port is not discovery.

```sh
capture_dir=$(mktemp -d "$PWD/hil/artifacts/session-v2-rx-XXXXXX")
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- \
  --port /dev/cu.usbserial-0001 --isolated-bench --servo-disconnected \
  --seconds 5 --diagnostics "$capture_dir/host.diag" \
  > "$capture_dir/host.log" 2>&1
```

Expected: correlated Report, Start/Ready, current frame receipts, then confirmed
Stopped. At least one frame and a clean Stop are required for exit zero.
Ready alone is not CAN reception, persistence or motor-motion proof. Preserve
the first failed run; do not reset/reflash/retry until a pass. A failed attempt
does not silently send Stop or restore the old image. Restoration, if needed,
is another approved source-bound flash, never an implicit rebuild.

## Evidence and bounds

- One serial owner/reservation; raw reads are at most 256 bytes with a 50-ms
  timeout. Serial open can affect reset lines. Total OS open/write/flush time
  is not guaranteed by this tracer.
- Discover and Start have at most two identical retries at 500/1000 ms and a
  1500-ms reply deadline. A failed/partial write or flush is uncertain, never
  retried. Stop has no retry and a two-second reply deadline.
- Original reads/times, offered writes/results, pre-session packets/errors and
  typed admission stay distinct. Packets begun before Start cannot establish
  scope even if completed later. Retention is at most 8192 owner records and
  256 KiB original bytes; exhaustion faults closed with explicit omissions.
- `host.diag` is a private, create-new post-close diagnostic artifact, including
  the existing bounded original-I/O capture. It is **not** a canonical v2 trace,
  `physical-stream-v1`, crash durability or indefinite recording. An interrupted
  export stays pending/partial. UI/recording migration is separate work.
- The small ESP binding has a four-packet runtime outbox. Controller uncertainty
  (bus errors, overflow, reset) latches the source failed without inventing an
  exact loss count or clean Stopped. Host Stop can time out; no automatic device
  recovery or detailed wire source-failure receipt is provided yet. Representative
  bus load, USB/reset timing and deployed startup behavior require HIL evidence.

See the [slice plan](../../docs/plans/session-v2-rx-cli.md) for software checks
and pending hardware acceptance. The historical malformed-byte cause, guarded
TX, servo motion and desktop integration are not proved by the fixture demo.
