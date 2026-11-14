# Finite C5 ECU telemetry fixture

A separate commissioning image, **not actuator control or general simulation**.
The [plan](../../../../docs/plans/c5-finite-ecu-telemetry.md) owns acceptance.
No traffic at boot; UART0 TX11/RX12 uses 115200. CAN uses TX4/RX5, 500 kbit/s
nominal and 2 Mbit/s data with normal ACK/error signaling on enable.

Build in the pinned environment from the [reference guide](../README.md):

```text
python3 hil/firmware/c5-fd-reference/tools/build.py ecu --telemetry
```

This creates `target/c5-fd-reference/ecu_telemetry/c5_fd_ecu_telemetry.bin` and
checks watchdogs and finite-policy linkage. It neither flashes nor opens a port.
Gateway, monitor, bench and receive combinations are rejected. Existing default
images and private bench protocol 1 are unchanged. This profile identifies as
protocol **2**, `fd-telemetry-20-v1`; the old exchange runner rejects it.

## Explicit finite authority

`ID` and `STATUS` are passive. `PREP <boot> <sequence> <value>` burns one window
per boot before any fallible controller call. Nonzero sequence is u32; value is
u16. The five-second deadline starts when PREP is accepted. After successful
worker enable, phase READY permits exactly one `GO <boot> <sequence>`.
`CLOSE <boot>` revokes future submissions, including before GO. No retry,
automatic reset, second window or unbounded transmission exists.

The worker submits at most twenty standard-ID **0x512**, FD+BRS, DLC15/64-byte
frames. Byte0=1, byte1=3, bytes2–5=sequence little-endian, bytes6–7=value
little-endian, byte8=index0..19; remaining byte j=(index+j) modulo256.
These are synthetic values, not a motor position. The application waits at least
100 ms after the previous SDK submission returns and for its matching successful
completion. Delays never create a catch-up burst. Controller retry count is zero.

Driver errors, wrong/duplicate/failed completion, missing completion through the
window deadline, regressing clocks or uncertain UART output stop new submissions.
An atomic gate orders closure against each software reservation. Closure first
prevents a reservation; a reservation first may still enter the SDK and transmit
after closure. The `reserved` count is distinct from `admitted` and `completed`.
Releasing a reservation never clears the closed gate. Checks bracket SDK calls; equality with the deadline is expired. The supervisor
can revoke while the worker is blocked. A call already entered may still admit
work; a deadline, CLOSE or host exit does not prove cancellation or electrical
silence. Interrupt/task watchdogs remain enabled. Every frame and buffer has
static boot lifetime, including failed submission/disable and late callbacks.
The node is never deleted/recycled after uncertainty.

## Host runner (physical opt-in only)

After a separate current HIL preflight, the explicit runner requires a selected
port, verified ECU MAC, exact built ELF and a **new** audit path. Example syntax
with deliberately unresolved operator values:

```text
python3 hil/firmware/c5-fd-reference/telemetry/run.py \
  --ecu VERIFIED_PORT --ecu-mac VERIFIED_12_HEX_MAC \
  --ecu-elf target/c5-fd-reference/ecu_telemetry/c5_fd_ecu_telemetry.elf \
  --audit NEW_AUDIT_PATH --authorize-isolated-telemetry
```

The helper checks exact identity/profile/inactive state, then durably writes and
fsyncs all twenty exact payloads, target boot/MAC/ELF and bounds **before PREP**.
Every reply must preserve identity. There is one PREP and GO; uncertain PREP still
gets best-effort CLOSE, never a retry. Completion/status observations and cleanup
outcomes are retained; a terminal audit failure preserves earlier failures.
Serial ownership is exclusive and DTR/RTS are deasserted; opening the bridge may
still cause a board reset. No resets are commanded. Board reset requires a new
explicit authorization and audit; this is not an endurance campaign.

This runner controls **only the commissioning ECU**. Gateway capture uses the
shared wire3 application owner, not a second private receive path. Start that
capture before authorizing telemetry and stop/archive it afterwards. ECU admission,
completion, gateway observation and offline archive bytes are separate evidence.
The runner cannot establish that a gateway received or recorded anything.
Product UI/API integration remains the next named batch slice, not hidden access
through this fixture. Virtual operation remains the product default.

## Offline checks

The portable C policy and exact generated payload fixture are in the portable
CTest suite. `tests/test_run.py` checks host authorization against that fixture.
`tests/test_firmware.py --sdk PINNED_SDK` compiles the actual app with real SDK
TWAI types, deterministic platform fakes and ASan/UBSan. These checks do not
establish physical reliability or resolve the previous Classic CAN incident.
