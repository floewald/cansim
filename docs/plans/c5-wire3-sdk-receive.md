# C5 wire3 SDK receive binding

Base: synchronized main `439612b` (PR152); branch `codex/c5-wire3-sdk-receive`.
Continue the accepted telemetry/recording-first batch with one explicit gateway
image profile. No flash or physical run. ECU periodic telemetry and shared host
background/UI/MCP activation follow; default inactive/bench/monitor profiles stay
separate. No CAN application-transmit entry point may be linked in this image.

## Outcome and boundary

The actual ESP-IDF application binds the portable wire3 owner to UART0 (11/12),
CAN TX4/RX5 at 500k/2M, bounded receive queues and a separate controller worker.
CAN is inactive at boot. Explicit Start reserves identity; controller enable must
succeed before Ready is written. ISR intake is gated until full Ready acceptance.
Normal mode can ACK/send controller error flags; receive-only is not listen-only.
Keep all watchdogs enabled and do not bypass SDK error or fault latches.

One high-priority supervisor owns protocol state. Potentially blocking SDK
create/enable/disable calls run in a lower-priority worker; the supervisor does
not claim it can preempt IRQ-disabled SDK waits. Startup/shutdown deadline is
one second and capture lifetime is at most 30 seconds. Expiry fails closed,
requests best-effort shutdown and never fabricates a successful Stop. Node and
callback storage are retained for the boot; uncertain operations are never
reused. Successful explicit shutdown permits another fresh capture epoch.

The binding uses one byte decoder and direct packet ingress to the runtime.
On a valid active Stop it gates ISR intake, asks the worker to disable, drains
all previously queued samples, and only then presents Stop to the portable
owner. Thus accepted receive prefixes precede Stopped. During this transition
additional control packets cannot replace the pending Stop. Failure fences any
partial pre-fault request before allowing a fresh passive Failed discovery.
A bounded UART writer treats partial/error/late completion as uncertain; no retry.

Receive timestamps are supervisor software-intake times, not controller/ISR
hardware timestamps. Queue loss, driver receive/error/bus-off callbacks,
startup/shutdown failures and deadline expiry preserve a platform first cause
and latch the portable Source failure. UART uncertainty separately closes output.
No automatic recovery, reset, transmission, or unbounded evidence retention.

## Acceptance and AI/API impact

Red-first tests execute actual supervisor/worker/callback code with deterministic
platform fakes and pinned SDK TWAI types. Cases: inactive boot; delayed/failed
enable; exact Ready gate; full FD64; Stop while ISR queue has a prefix; disable
failure; expiry; overflow; uncertain UART; stale worker generation; fresh versus
partial pre-fault discovery. Host parse uses the same wire3 contract. Strict C,
ASan/UBSan, explicit profile-selection tests, pinned cross-build with watchdog
and no-transmit symbol checks, then final core/docs gate. One bounded reviewer
checks ordering and uncertain-operation handling. Tests are not HIL evidence.

This profile implements the existing shared protocol, not a private AI control
route. Product desktop/MCP capability remains off until the shared background
provider is implemented and tested. The finite host owner/recordings are ready;
a finite, explicitly authorized ECU telemetry profile is the next firmware need.

## Resume

PR151/PR152 are merged with reviewed trees. Implement and verify this SDK binding,
then continue finite telemetry and the shared host provider. A physical deployment
is a separate described run with current role/port/wiring/ownership preflight.

## Offline checkpoint

The initial actual-code test was red before the binding existed; profile-selection
test was red before `--receive` admission. Sixteen actual supervisor/worker/ISR
scenarios pass with strict C warnings and ASan/UBSan against pinned SDK TWAI types.
The actual UART success transcript is checked byte-for-byte against its fixture;
it drives the real Rust owner through two full FD64 frames and a clean Stop.
Fourteen focused Rust owner tests and three build-profile tests pass.

Bounded review found a consumed-read batch could bypass the fresh diagnostic
fence. A regression reproduced that output before repair; the actual app loop
now snapshots failure before reading and fences the remaining batch plus a
partial tail when failure appears. The stale complete request, tail continuation
and fresh request cases pass. Reviewer closure PASS by inspection, no independent
rerun. The updated pinned cross-build passes: application 212576 bytes, SHA-256
`a7e6cf636fba3c4dcc842308c5e37588f013a55eaba0ee463773611485b5d0a9`.
The helper verified watchdogs and no linked CAN transmit entry point. The final `cargo xtask check` core gate passes; docs/diff checks pass. No serial port, controller or hardware was touched by these checks.

Next eligible outcome after integration: a separate explicitly started finite ECU
telemetry profile, with fixed synthetic FD payload/ID/rate/count limits, no traffic
at boot, first-fault closure and durable host authorization before activation.
Keep this bench generator distinct from general cyclic simulation policy; no
actuator or automatic recovery is included. Then compose both sides through the
shared host owner/background job and expose equivalent desktop/API operations.
