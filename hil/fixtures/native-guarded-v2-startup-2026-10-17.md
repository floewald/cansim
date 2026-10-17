# Native guarded-v2 startup attempt — 2026-10-17

Result: **handshake failed; native receive/chart/recording acceptance pending**.
One approved Connect attempt, no Arm/target/Disarm, flash, reset command,
automatic reconnect, analyser acquisition or ECU serial open. This is a
metadata-only failure receipt, not a promoted raw fixture or repaired cause.

## Scope and preflight

Clean main `c1e20102ac7216640f095cd9739fdebd3c2b1947`. Operator freshly
confirmed gateway `/dev/cu.usbserial-0001`, ECU `/dev/cu.usbserial-6`, unchanged
isolated Classic 500000-bit/s bench/termination/shared ground and absent servo.
The analyser was reconnected to the gateway as before; it was not operated.
Both cu/tty aliases had no owner immediately before and after this attempt.
Historical deployed profile is guarded-v2; this attempt did not obtain a live
capability response and cannot independently verify current firmware identity.

Built a local debug `.app` from that clean source with the existing Tauri CLI,
offline/locked Cargo, reference Node/npm and a command-only bundle-active
override. No tracked configuration change or firmware build. Native access
worked using bundle ID `io.github.floewald.cansim`; earlier full-path selection
stalled/reported a locked Mac and did not start capture.

In actual `tauri://localhost` Operate, selected the gateway endpoint, confirmed
the two preflight checkboxes and enabled **Record traffic from Connect**. Clicked
**Connect capture** once. UI then reported a closed historical receipt, handshake
deadline failure, no transmit permission, no frames and no chart samples.
No reconnect/reset/finalization was attempted after failure.

## Preserved evidence

Original app directory:
`/Users/florianewald/Library/Application Support/io.github.floewald.cansim/recordings/guarded-v2-787059e7ae9e73f8ec953ccba577b151/`.
Ignored evidence copy: `hil/artifacts/native-guarded-v2-startup-k46Ohi/`, including
the original `capture.csrs`, its `.pending` marker and offline `inspect.log`.
Raw files remain local. No old evidence or pending marker was removed.

| Evidence | Result |
| --- | --- |
| Original prefix | 3 records; each is the same 16-byte Discover request, LocallyAccepted. Host write-start times 13966, 537542 and 1062220 µs. Local acceptance is not wire/device receipt. |
| Received evidence | No positive Read, framing, packet admission, Ready or CAN record. No device timestamp or capture origin established. |
| Failure | `capture-control reply deadline expired; device boundary unconfirmed`. Shared discovery deadline 1.5 s, before native's outer 3-s limit. Bounded discovery retries are inside this one Connect, not repeated operator attempts. |
| UI closure | Resource closed; Stop unconfirmed; retained receipt omission counts 0/0. No control command history. |
| Optional recording | Submitted/acknowledged 3/3. Offline page independently verifies all 3 records as Incomplete with no terminal summary. Inspector exits 1 deliberately; not a failed integrity read or finalized success. |
| Required audit | Not created: setup creates the scoped audit after Ready, which was never reached. |
| `capture.csrs` SHA-256 | `200d5dd9eb76028012ab318bdea44eec5b8d6d894e17c733c1d9881532c8c88b` |
| `.pending` SHA-256 | `ce1097ccd372a11f53d8532d1dd47e61cbe82ad8b907455ddf8909b706723cff` |

## Bounded analysis and next decision

Fresh-context read-only analysis checked the original prefix, native setup,
guarded serial adapter and headless composition. Both use the same explicit
115200-baud/50-ms bounded opener and default session owner. Positive reads are
retained before parsing, so this attempt is not evidence of parser/UI filtering
or a chart/CAN decoder defect. No serial-setting divergence was demonstrated.

| Hypothesis | Smallest discriminating evidence |
| --- | --- |
| Gateway did not receive/respond, was not running, or endpoint/profile differed | Synchronized UART request/reply observation; do not assume a wiring/firmware cause. |
| Reply existed on UART but did not reach host reads | Same UART observation paired with sole-reader I/O outcomes. |
| Reply arrived after discovery's bounded deadline | Timestamped UART and host outcomes across that boundary. |
| Parser/UI discarded received reply | Not supported here: there is no positive Read record to discard. |

The optional trace lacks idle read outcomes and individual partial-write/flush
events. Native setup does not attach the existing bounded `DiagnosticSerial`
wrapper. Recommended next **software** slice: diagnostics-only attachment with
offline no-response composition proof, preserving ownership, limits and
authority. Existing `retries_are_exact_bounded_and_stop_at_first_uncertain_write`
already verifies silent-peer discovery failure; do not duplicate it or tune
timeouts merely to obtain a pass.

After that, request permission for exactly one diagnostic Connect with bounded
host I/O plus synchronized UART capture. No further hardware action is approved
by this receipt. Root cause, CAN health, native live chart/selection, finalized
recording, TX/RX UI cycle and servo behavior remain unproved by this attempt.
Source is closed and unowned; the app remains open on its historical failure.

Documentation-only verification: check Markdown/local links and diff. Do not
rerun unchanged software suites or firmware/HIL simply to publish this receipt.
