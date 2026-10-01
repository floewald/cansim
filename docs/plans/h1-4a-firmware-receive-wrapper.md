# H1.4a ESP32 receive-only firmware wrapper

**Status:** The host-tested portable composition root is complete: it joins the
bounded stream parser, capability-report lifecycle, shared metadata source, and
evidence queue without platform I/O. The ESP-IDF gateway wrapper now feeds its
UART0 protocol bytes and timestamped TWAI receives through that root; the safe
ESP-IDF image compiles. It follows the reviewed
[H1.4a payload contract](h1-4a-receive-payload-contract.md). A physical build
needs the intentionally ignored local board-role configuration, and flash/HIL
verification remain unperformed. The host now has an explicit-port,
cross-platform, receive-only serial transport and bounded CLI tracer: it sends
only the capability request, turns received bytes into typed facts, and appends
them to a source-aware application inspection. The desktop has a matching
explicit-port read-only live trace panel, but neither path is HIL-verified or
has durable live recording.

## Immediate outcome

On the explicitly isolated physical gateway profile only, turn the already
host-tested H1.4a portable payload/stream code into a USB-UART0 protocol
endpoint that can:

1. accept one exact empty, nonzero-ID capability request;
2. return the correlated fixed Classic-CAN capability report; and
3. forward valid TWAI Classic-CAN receive observations as COBS/CRC events.

Every emitted report/event retains a boot ID, configuration epoch, monotonically
assigned stream sequence, software-receive device time, and the fixed
500-kbit/s Classic profile. This is receive-only and has no physical CAN
transmit function.

## Fixed boundaries

```text
USB/UART0 bytes → bounded portable stream parser → exact capability request
                                                     ↓
TWAI receive → bounded evidence queue → portable payload builder → UART0 bytes
```

- The USB/UART0 protocol lane contains binary COBS/CRC packets only. The
  physical image defaults must select `CONFIG_ESP_CONSOLE_NONE=y`,
  `CONFIG_LOG_DEFAULT_LEVEL_NONE=y`, and `CONFIG_BOOTLOADER_LOG_LEVEL_NONE=y`.
  Gateway source contains no `ESP_LOG` / normal console writes. The static
  contract checks both source and generated `sdkconfig` values after a build;
  it must not mistake a source grep for console isolation. Boot-ROM reset bytes
  are the sole permitted exception and remain an expected stream-recovery case.
  Any optional developer output uses separate TTL pins, is output-only and
  lossy, and is never a command/TX lane. A terminal monitor may not attach to
  the primary protocol port concurrently.
- `TxRequest` and `TxResult` are rejected/ignored without TWAI side effect.
  `h1_gateway_twai_espidf.c` retains no transmit function and a zero controller
  TX queue length.
- The host selects adapter/channel; neither is accepted from gateway payload.
- H1 uses only standard, non-remote Classic CAN with DLC `0..=8` and software
  receive time immediately after `twai_receive` succeeds. A dedicated adapter
  seam returns the validated frame plus that captured time to the queue layer;
  a queue/writer must not obtain a later timestamp. A nonzero boot ID is fixed
  for one running firmware instance, configuration epoch is the fixed H1
  physical profile value, and stream sequence is assigned only on evidence
  admission then resets only with a new boot ID. Unit tests inject the clock.
  It makes no CAN FD, hardware timestamp, exact wire-order, or successful
  ECU-processing claim.

## Queue and loss policy

The wrapper owns bounded, fixed-memory state. It must not write from the TWAI
receive path directly, because a slow USB peer must not silently turn into an
unbounded delay or discarded evidence.

1. An admitted observation receives its stream sequence when it is added to
   the outgoing evidence queue, not when the controller first offered it.
2. If that queue is full, count unavailable observations and enqueue one later
   `Gateway loss` event before subsequent observations whenever capacity allows.
   The exact count is an event-stream-fact count, not a CAN-frame count.
3. Capability responses have separate bounded capacity and may not displace an
   admitted observation or its loss evidence.
4. H1.4a emits no developer-text/diagnostic event. Later diagnostics occupy a
   third, lower-priority capacity and can never consume evidence capacity.
5. UART write failure/timeout stops the protocol session and makes subsequent
   loss/session truth explicit in the later host adapter; it never retries a
   CAN action because there is no CAN action in this slice.

The exact queue capacities are implementation constants measured and documented
with the firmware. They are not claimed to sustain automotive bus load.

TWAI `RX_QUEUE_FULL` / `RX_FIFO_OVERRUN`, and a controller message that this
fixed profile cannot represent (extended, remote, or invalid DLC), create a
`GatewayLoss(Unknown)` plus the appropriate degraded/controller-health fact
when evidence capacity returns. The gateway must not invent an exact count for
those controller-side conditions. Portable C adds builders/tests for health,
controller state, and loss before the wrapper uses them; priority tests prove
loss evidence precedes a later retained observation.

**Current wrapper limit:** it turns the relevant TWAI alerts into
`GatewayLoss(Unknown)` only. The typed degraded/controller-health facts are
not yet queued by the runtime, so this plan's health-detail acceptance claim
remains open rather than being implied by a successful safe build.

## Protocol-session state

The firmware state is bounded and explicit: `Disconnected`, `Negotiating`,
and `Active`. A valid capability request moves a connected byte stream to
`Negotiating`; the correlated capability report must be successfully written
before any event bytes for that serial session. Events observed before that
point are an explicit session-start non-claim, not a hidden continuous trace.

On confirmed UART write failure the gateway enters `Disconnected`, stops normal
egress, clears bounded queued items, and remembers that the interrupted session
has unavailable evidence. It performs no CAN action. After serial recovery a
fresh exact nonzero capability request is required; the new report is written
first, then one `GatewayLoss(Unknown)` is emitted before later retained events
to disclose the unavailable previous session. Host serial integration resets
its correlated receive session at the same confirmed disconnect/reconnect
boundary, so it cannot join two sessions as continuous evidence.

## Acceptance checks

| Claim | Evidence | Near miss |
| --- | --- | --- |
| UART fragments and concatenated packets recover safely. | Portable C stream test, then ESP-IDF wrapper test seam. | Corrupt fragment cannot be joined with the next packet. |
| Only exact discovery yields a report. | Portable C classification test and firmware test of zero/wrong/nonempty IDs. | `TxRequest` never reaches any controller call. |
| Valid TWAI receives become only Classic observation payloads. | ESP-IDF adapter seam test with a fake `h1_can_frame_t` / output packet. | Extended, remote, or oversized DLC is rejected as protocol/health evidence, not converted to a frame. |
| Loss cannot disappear behind slow UART or controller overflow. | Deterministic bounded-queue test checks explicit loss before the next retained fact; TWAI alert/unrepresentable-input test produces unknown loss plus health. | A full evidence queue cannot overwrite an observation silently. |
| Protocol and logs do not mix. | Static source contract plus built `sdkconfig`: console/log/bootloader output are disabled on UART0. | Reset noise recovers only at a delimiter and does not become an event. |
| Time and session identity retain their stated meaning. | Injected-clock adapter seam test proves receive-time capture; lifecycle test covers boot/config/sequence and reconnect. | Queue/write timing cannot replace controller-return time. |
| Write failure cannot create a false continuous trace. | State-machine test proves fresh capability report, then unknown loss, before later events after recovery. | Old queued bytes cannot leak into a new session. |
| Receive-only stays non-actuating. | Static contract proves zero `twai_transmit`, zero controller TX slots, and no TX envelope execution. | Valid `0x10` cannot alter the queue or call a controller send. |

## Verification / non-claims

First run the portable C host suite and source-level firmware contract. Build
the ESP-IDF image only after the wrapper tests are present; flash remains a
separate operator-authorized HIL step. A completed build proves neither USB
delivery nor CAN observation; HIL evidence will record the exact board role,
port, firmware manifest, and observed trace.

This checkpoint intentionally does **not** add host OS serial discovery,
Cansim UI live updates, recording, motor command transmission, arming/grants,
or the H2 target-position demo.
