# Rewired bench: UART requests observed, no discovery reply

Result: **outbound request observed at assigned RX0; gateway reply absent at
assigned TX0; live cause still unknown**. Metadata-only analysis from clean
`974817c1a977e54cca0a9f010db72fd54d4628fb`; no runtime/firmware changes.
This follows the [earlier captures](native-guarded-v2-paired-2026-10-17.md).
Original captures remain local/ignored, not promoted regression fixtures.

## Scope and intervening checkpoints

1. After the operator reported restoring a loose analyser GND, a separately
   approved paired attempt produced another bounded evidence-exhaustion failure.
   Originals: `hil/artifacts/native-guarded-v2-ground-restored-XTFlpU/`.
   The 65280 retained read bytes contained 12913 leading zeros then 52367 bytes
   repeating the previously observed ECU-log suffix. The 30 s waveform stayed
   all high. No live source identity or UART timing was established. No reset,
   flash or control followed; this did not resolve the measurement uncertainty.
2. The operator then completely rewired the bench and confirmed gateway
   `/dev/cu.usbserial-0001`, ECU `/dev/cu.usbserial-6`, against the stated
   isolated Classic 500000-bit/s/shared-ground/termination/probe mapping and
   servo-disconnected preflight. One approved five-second **passive analyser**
   capture, no serial open, saved 10 million samples at 2 MHz and exited zero.
   Originals: `hil/artifacts/analyser-passive-rewired-7OHyNi/`. D2/D3 activity
   returned; offline D3 decoding annotated 50 `0x101`, 10 `0x102`, 60 ACK/EOF.
   D0/D1 stayed high, compatible with idle UART. This proved neither UART
   delivery nor which rewiring change mattered.
3. The operator separately approved the single paired Connect below. Later
   reported moving the bench to make keyboard space. This does not invalidate
   the completed capture or certify current clip contact; no later acquisition
   was made.

Both serial aliases and the analyser were unowned before/after each run; no
owner was terminated. The same running native binary was used, SHA-256
`d246cec59e276a0e99879746e5763dcf789cdc62d10ff201709cbf6af409f4da`.
It was built at `1651579`; intervening changes are receipts only. No reflash,
intentional reset, ECU serial access, Arm/target/Disarm or hidden recovery.

## One paired attempt after rewiring

Original app directory:
`/Users/florianewald/Library/Application Support/io.github.floewald.cansim/recordings/guarded-v2-365b43a13349255d81afbcb3c6266ff6/`.
Evidence copies, waveform and derived decodes:
`hil/artifacts/native-guarded-v2-rewired-paired-Tpwgjr/`.

In native Operate, selected gateway `0001`, confirmed both preflight boxes,
enabled optional full trace and serial diagnostics. Started analyser first,
then clicked Connect once. No retry after failure.

| Boundary | Observed evidence |
| --- | --- |
| Host | 3 accepted 16-byte Discover writes and successful flushes; 29 TimedOut reads; no positive Read, Report, Ready, CAN admission, audit creation or control. |
| Diagnostics | Exported 35 events/48 bytes, no truncation. Source closed, Stop unconfirmed, omitted records/bytes 0/0. |
| Optional trace | Submitted/acknowledged 3/3. Independent offline reader verifies only 3 Discover records as Incomplete, with no terminal summary; expected exit 1. |
| Analyser | Exit 0; 60 million samples at 2 MHz = 30 s. D0–D3 labelled/enabled; raw D0..D7 transitions 0, 210, 720, 15858, 0, 0, 0, 0. |
| Assigned gateway RX0/D1 | 115200/8N1 UART decode yields 48 bytes, exactly equal to the three original host writes, including delimiters. This is request arrival at the probed point, not firmware admission. |
| Assigned gateway TX0/D0 | Constant high throughout; zero decoded UART bytes. No reply before or after the host deadline within this waveform. |
| CAN probe D3 | 300 `0x101`, 60 `0x102`, 360 ACK/EOF annotations. CAN-shaped activity continued, but the installed decoder does not validate CRC and 2 MHz gives only four samples per bit. Not complete-bus or native receive proof. |

| Original | SHA-256 |
| --- | --- |
| `waveform.sr` | `ced9609aae43e1817d24979e4c84152e62ba18f744ff25a26818a1a673e8a47e` |
| `serial.diag` | `53395ffd6e3af925c78f8096086b5448551ee8d5d8de8cc5f145c2f9b699a458` |
| `capture.csrs` | `862e49d48457a6022355c70e89ab1feb0392679acd3aa8a04976a8e636bf5466` |

## Code-supported mechanism, not a live-state diagnosis

Fresh-context review independently compared all 48 request bytes. The requests
are not merely locally accepted writes anymore; the sampled RX0 point contains
them. The symptom is upstream of UI projection/decoding, around gateway UART
admission/response generation or its physical UART path. Live firmware identity
and runtime state remain unknown because no report was received.

The [guarded ESP step](../firmware/h1-gateway/main/h1_gateway_guarded_v2_espidf.c)
checks controller alerts **before UART intake**. Bus-off/error/passive, RX
overflow, peripheral reset, alert-read failure or ambiguous terminal evidence
latch the source Failed. A Failed runtime returns before UART intake; the
[portable runtime](../firmware/h1-portable-cores/src/gateway_rx_runtime_v2.c)
also refuses reads/writes in Failed. Consequently even Discover becomes silent.
That path does not stop the TWAI controller, so continued CAN traffic/ACK does
not rule it out. An earlier loose CAN wire is a possible trigger, not a proven
one; neither its occurrence nor the live latch was observed.

Healthy Idle/Capturing/completed Stopped code answers Discover without rejecting
reused request ID 1. An occupied reply or unresolved Stop can instead be busy.
Relevant runtime/platform/UART sources are unchanged from the historical
guarded deployment at `c5c4d27`; that is not a fresh image/identity readback.
No current evidence warrants timeout tuning, parser/UI repair or a reset merely
to obtain a pass.

## Verification and next decision

Rebuilt only the existing host test targets and ran these three CTest entries:
`h1_gateway_v2_rx_runtime_tests`, `h1_gateway_v2_guarded_runtime_tests`,
`h1_guarded_v2_platform_tests`: **3/3 PASS**. Log:
`/tmp/cansim-discovery-fault-inspection-build.log` (build); CTest result reported
in the investigation. They cover healthy discovery and failure/write latching;
no new regression or physical cause is claimed. No unchanged whole suite rerun.

Next discussion: keep the physical-control/source fault latch, but consider a
separate bounded read-only fault/discovery report that survives that latch.
Such a change must not admit Start/Arm/Move, clear faults, invent clean Stop,
discard uncertainty or restart the controller. It needs contract/ownership
review and a fault-then-Discover near-miss test, not simply removing early
returns. This receipt does not authorize that implementation or another
hardware experiment. Alternatively, live-state evidence needs a separately
named diagnostic procedure; it is not inferred from a successful restart.

Current source/analyser released; app retains historical failure. New movement
or rewiring requires current preflight before further capture. Documentation
acceptance is exact provenance/claims, current handoff, Markdown/link and diff
checks only. No raw evidence is committed.
