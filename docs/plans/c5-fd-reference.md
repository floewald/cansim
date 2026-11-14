# C5 CAN FD reference firmware

Independent build-only worktree from synchronized main b077bdb. The Mac
matrix branch and the parked HIL tree are separate. This reference is a
synthetic FD gateway/ECU comparison for the later Rust gateway. It has no
motor/servo actions, private ARXML, desktop connection or Vector dependency.

## Items and acceptance

1. Define two independent roles on one isolated FD network. Both ends agree
   on nominal/data timing, standard identifiers, FD+BRS format and 12-byte
   payloads. Network selection belongs to the transport.
2. Implement a host-testable C codec/state machine. One exchange per instance;
   the gateway issues one request and accepts only the matching reply. Other
   nodes, Classic frames, wrong lengths/flags and malformed content have no effect.
3. Cross-build the ECU role for ESP32-C5 with outputs inactive at startup.
4. Cross-build the gateway role. Keep monitor-only reception separate from
   the exchange logic. Physical activation needs a later approved board
   mapping, session/authority path and required command audit.
5. Exercise both roles directly on the Mac, including a missing responder,
   wrong reply and listen-only behavior. Missing evidence never becomes success.
6. Pin the SDK and toolchain. Record exact build invocations, images/hashes
   and remaining wire checks. No flash, board discovery, reset or device access.

## Wire contract

Standard IDs 0x510 request and 0x511 reply, FD+BRS, DLC 9 (12 bytes).
Byte 0 is version 1; byte 1 is 1 (request) or 2 (reply). Bytes 2–5
carry a nonzero little-endian sequence; bytes 6–7 an arbitrary unsigned
little-endian test value. Bytes 8–11 are zero. The reply echoes the sequence
and value. This is synthetic data and never actuates an output. The one-shot
instances require explicit initialization; there is no timeout retry.

## API and evidence boundary

The host rehearsal returns a JSON document with original frame IDs, form,
length, payload bytes, modes and correlation result. It executes the same C
role logic used by each image. A script can exercise success, passive-mode
silence and missing responders locally without opening any hardware.
The owned ARXML describes the same frames and can be inspected via the
read-only matrix MCP on the separate wide-length importer branch. There is
no new MCP transport or physical authority. A host/desktop C5 Run provider
will require a separate revisioned session, command audit and fault policy.

## Build and acceptance boundaries

- The ordinary project build must pin ESP32-C5, the exact SDK revision, compiler,
  selected role and output directory, leaving the bus inactive at startup.
- The explicitly selected finite listen-only build uses only the verified RX
  pin with TX unassigned. Sample counts must distinguish delivered versus
  omitted frames. Its compiler receipt is not an observed physical capture.
- No timing claim follows from the host or image build. On a verified isolated
  bench, first validate two active FD peers plus the passive observer. A later
  guarded one-shot physical round trip must distinguish controller completion,
  ECU receipt and matched application reply.

## Evidence collected on the Mac

| Item | Software evidence | Physical follow-up |
| --- | --- | --- |
| Wire contract and shared codec | Golden 12-byte request and reply, every field checked. The ARXML in both directions encodes the real C-produced frames byte for byte in cantools 45.1.2. Cansim's read-only matrix tool at e48ae61 returns both FD IDs with the original source digest. | Independently observe bytes on the FD wire. |
| ECU and gateway modes | Strict C11 host tests, including a wrong BRS mutation, wrong ID/form/length/header, stale reply and one-shot state. Sanitizer run passed. | Independently validate the actual controller and board configuration. |
| Two nodes | The Mac JSON rehearsal returns two frames and matches value 677 with both roles in exchange mode; a missing/passive ECU yields one request and a passive gateway yields none. | Wire timing, ACK and controller completion require a real bench. |
| Inactive role images | Separate clean ESP32-C5 builds with ESP-IDF v5.5.5 and RISC-V GCC 14.2.0 `esp-14.2.0_20260121`. Each role produced identical bytes in repeated local builds. The linked images contained no TWAI creation, enable or transmit entry points. | Boot, board identity, pins and electrical acceptance remain open. |

The inactive gateway application image is 145056 bytes, SHA-256
`8c07f062ca5ca97065a87e808a74db577853b411bf7237557b178fdf66468a3b`.
The inactive ECU application image is 144944 bytes, SHA-256
`8d04077c2d2ad417f9cc149e62dc5bf91cdde955cb85701a7c534fd643ed5e84`.
These are application-image hashes from this checkout. A deployment bundle,
board-specific flashing parameters and authority are a separate step.

The optional gateway monitor cross-built with a synthetic RX GPIO and the
candidate 500 kbit/s / 2 Mbit/s timing. Its final application image is 173984
bytes, SHA-256
`82c12ebff26efd889d10ad9278fc8d9997d5dbfcacb0a9163fb4b77b0921d099`.
The linked ELF contains TWAI initialization, enable and ISR receive and
contains no TWAI transmit entry point. This image has no board pin acceptance.

Independent review found three monitor issues. The corrected monitor counts
zero-flag error callbacks, retains the node after failed quiescence, and
records original phase/error and cleanup error in RAM. A reviewer checked
all three fixes. Ten Mac tests against pinned SDK TWAI types and a fake driver
cover full FD/Classic/RTR capture, empty success, startup and shutdown failures.
The SDK's potentially unbounded enable wait and hardware FIFO loss are still
outside the software claim. The one-second interval begins after enable returns.

## Resume

All six software items are complete. Rehearse using the host command in the
operator guide. The next engineering item is a bounded host session and
audited physical FD exchange before offering the C5 gateway in Run. The
initial on-board evidence can instead be gathered using the passive monitor
after the boards arrive and the isolated setup is freshly verified.


## Passive export preparation — software only

Outcome: an explicit RX-pin monitor build emits the bounded capture over USB
Serial/JTAG, and an offline script converts one complete saved log to JSON.
No physical operation, flashing, session, outbound traffic or Cansim Run
provider is included. Numeric GPIO acceptance does not validate the board.

| Claim | Evidence and near miss | Still unproven |
| --- | --- | --- |
| Explicit RX and no CAN TX | Profile admission tests; pinned C5 build checks listen-only linkage and absence of transmit. Invalid or omitted pin rejected. | Pin/electrical suitability, USB access and wire behavior. |
| Bounded records, error counters | Ten fake-driver tests, including stop failure; actual firmware output feeds the offline extractor. Partial/duplicate, interleaved-boot and invalid frame logs rejected; input is capped at 1 MiB. | FIFO loss and capture during potentially unbounded enable. |
| Script access | Saved text converts to JSON without device access; original remains available. | Automatic capture, live API, physical authority and audit. |

Automation impact: covered for offline extraction; physical control has no
product capability change. A later active two-board pair requires a host-owned
explicit port/role and isolated bus selection with matching timing and full
identity, expiring one-use authorization, durable audit admission before each
request and response, one request and at most one correlated reply, finite
read/write and shutdown deadlines with no retries, and failure/cancellation
semantics that report uncertain in-flight TX. Report controller completion,
independent bus observation and matched application reply separately. Verify
actual SDK completion semantics and quiescence with fake-driver tests plus
pinned cross-build before a freshly authorized physical attempt. These are
missing software deliverables, not claims of hardware acceptance.

On this Mac, the SDK v5.5.5 / `esp-14.2.0_20260121` monitor build with
synthetic RX GPIO 4 produced a 174896-byte application image, SHA-256
`f42188beaa38f80b02f4400881943f8f84444bc4bd1ebfcb6da803447a410a65`.
Profile admission and extraction tests, ten fake-driver cases with actual
firmware-to-extractor composition, and `cargo xtask docs` pass. No hardware
was opened. The image is not a board-approved deployment bundle.

## Active policy prototype — no physical runner

A separate pure C policy now fixes one role, sequence, value and a maximum
five-second monotonic interval per boot. The gateway can construct one request;
the ECU admits at most one byte-for-byte scoped request and constructs one
reply; the gateway matches only its pending reply. A check at or after expiry, a time before the declared start, or explicit
revoke latches the policy closed. It does not call the controller or implement a
serial session. This policy cannot cancel a frame admitted by a driver.
The prototype Python coordinator uses fake peers, creates a new audit file and
syncs its preauthorization before asking either fake peer to arm, and makes at
most one fake send. It appends and syncs a terminal record with simulated peer
results, whether a send was attempted (whose outcome remains uncertain), and
both cleanup outcomes. It exposes the original exception, cleanup exceptions
and terminal-write failure separately; a failed terminal sync cannot prove what
bytes reached storage. Only arm-attempted peers receive cleanup. These are
fake-only records and cleanup is not proof of device quiescence. It is
not an operator tool: peer identity, bounded transport operations, physical
result audit and actual firmware integration are missing.

The pinned C5 driver calls the HAL start inside `twai_node_enable`; the C5 HAL
can wait indefinitely. Host timeouts cannot cancel that call, and the API's
`twai_node_transmit` reports queue admission while `on_tx_done` reports the
controller outcome. An active-controller startup and shutdown design must
establish bounded fault handling, including loss while TX is in flight, before
this policy can be connected to physical outputs. Investigate a bounded driver
or an independently reviewed external inhibit; simply cancelling a host task
is insufficient. Tests do not establish hardware behavior.

The C policy's host test runs under address/undefined sanitizers and exercises
wrong BRS/value, one-use, expiry, clock reversal and revoke. The pinned SDK
cross-build compiles the policy into the inactive gateway component; the linker
eliminates the unused policy and the resulting inactive image retains the
previous SHA-256. Fake coordinator tests cover audit-before-arm, no mutation on audit failure,
timeout after send, both cleanup failures and terminal-audit failure. Neither test authorizes or implements an FD exchange.

## Companion LIN and capture evidence

The same C5 pair now has a [LIN reference](../../hil/firmware/c5-lin-reference/README.md)
and a [first-session guide](../../hil/docs/c5-fd-lin-preparation.md).
The host C roles and Rust fixture agree on the protected identifier,
payload and checksum. Both inactive LIN roles and a finite opt-in RX-only
image cross-built against pinned IDF v5.5.5. Fake-driver tests and
independent 2 MHz / 19,200 baud sampled-CSV cases cover the offline
inspection route. Independent review found ambiguous mixed-boot FD logs
and potentially incomplete LIN transcripts. Red-first regressions now
enforce the FD capture order and LIN stored-event/retained-byte counts.
No hardware operation or deployment was performed.

## Authorized isolated bring-up — 2026-11-14

User requests flash, one test, then related implementation. New Waveshare C5
pair only; servo absent. Gateway UART serial 5B90037250, ECU 5B90037242;
GPIO4 -> Click RX (TCAN TXD), GPIO5 <- Click TX (TCAN RXD), STB grounded,
3.3 V VIO, shared ground, local supply rails, measured termination 59.8 ohms.
Both ports are UART bridges, not native USB Serial/JTAG. Default inactive
profiles remain unchanged; a separate bench profile is opt-in.

One private JSON-reporting CLI verifies role, MAC, boot token, ELF identity,
pins and timing before durable scoped authorization for both boards. Each
boot admits one five-second session, one 0x510 FD+BRS request and at most one
byte-matched 0x511 response at 500k/2M. No motor commands, retries, recovery,
re-enable or automatic traffic after reset. Controller callbacks and matched
application reply are separate evidence; a short raw analyser capture is
independent evidence, not automatically decoded FD proof.

SDK review permits this isolated non-actuating experiment conditionally:
application admission and host observation are bounded, but the unmodified
SDK's controller enable and clock-ready waits can hang. Retain watchdogs and
CAN-inactive reboot behavior. STB grounded means protocol ACK/error signaling
starts at enable, before GO. Expiry/revoke prevents further app admission but
cannot cancel an in-flight frame. Disable returning is not independent proof
of physical quiescence. On timeout/fault, stop and report uncertain controller
state; require operator power-off before another physical attempt. This limited
experiment does not satisfy the future production hard-quiescence requirement.

Deep-lane gate: parser and policy negative tests, host preaudit/order/timeout
checks, actual firmware cross-build and scoped independent review before flash.
Automation coverage is the private explicit-port CLI and its JSON/audit; no
new product MCP capability or desktop transport is claimed.

### First exchange completed

The [audited bench implementation](../../hil/firmware/c5-fd-reference/bench/README.md)
is built and measured. Both writes verified; identity checking exposed a startup
race in the new host helper (ID sent during bridge-triggered boot). A fixed
750 ms boot intake with retained bytes resolved that before any CAN enable.
One 500k/2M FD+BRS request/reply passed, with successful TX callbacks, matching
application results, zero reported errors/drops and normal CLOSED receipts.
The 10-second, 24 MHz analyser recording independently decoded both exact
12-byte payloads and ACKs. No second physical exchange followed.

Independent review caught unchecked short audit writes and worker priority
starvation; both were fixed before flash. Thirteen host/offline-verifier tests,
parser and active-policy sanitizer checks, seven prior coordinator tests,
fourteen actual-worker fake-driver cases and both pinned bench cross-builds
passed. These do not prove real watchdog/reset scheduling or guaranteed
physical quiescence. A reusable offline verifier now compares the saved
annotations with the command audit; hashes preserve input identity, not an
unverified provenance claim. All physical artifacts remain local.

The remaining product integration is the C5 shared transport/session provider:
Run UI and automation must share discovery, ownership, capture, fault reporting
and audit authority. Do not connect this private text protocol to arbitrary
production TX or claim the old Classic CAN issue is solved.

Final regression: the ordinary inactive gateway cross-build remains byte-for-byte
identical to the previous 145056-byte image and contains no TWAI initialization
or transmit symbols. Documentation/whitespace checks passed. No raw physical
trace or generated binary is included in the commit.
