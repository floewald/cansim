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
