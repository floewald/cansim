# Gateway startup-stage diagnostics — software checkpoint

Base synchronized da661ae (PR #82 receipt/probe correction); branch
codex/gateway-startup-stage-diagnostics. User authorized diagnostics preparation,
not flashing/probe changes. Incident evidence: [Source-fault run](../../hil/fixtures/source-fault-hil-2026-10-18.md).

## Outcome / limits

Preserve the attempted startup stage, pending/completed call and exact SDK
result through real UART and CAN startup adapters. Keep the guarded main loop
unchanged on failure; no retry, fallback, fault clearing or fabricated readiness.
Record bounded saturating service/RX/prepared-request/write-attempt/result facts
for the source-fault test image. A local runtime-init rejection is ESP_FAIL,
not an SDK error. Distinguish attempted write, API acceptance and physical output.

Use one optional platform-owned RAM record, no heap/queue/event history or
callbacks. Ordinary profiles use null diagnostics. The source-fault app exposes
a volatile-field debugger-readable symbol; it does not emit debug text on binary
UART0. Normal wrappers remain available and use the same operations/order.
This checkpoint does not yet make the record observable through the analyser:
GPIO/other out-of-band exposure needs a verified free pin and a separate bounded
observer slice. No wire-grammar, UI, portable-domain authority or firmware repair.

## Evidence matrix

| Claim | Focused evidence | Near miss / still unproved |
| --- | --- | --- |
| Actual startup error retained | Real UART/TWAI/platform composition with injected SDK failure at each stage, short-circuit and cleanup assertions | Successful init follows unchanged order; SDK/peripheral behavior remains fake |
| Fault diagnostics remain read-only | Actual source-fault startup/step plus real UART wrapper consumes fixture Discover and emits encoded Failed report | Malformed bytes do not prepare a reply; zero/short UART write remains latched closed |
| Observation does not grant control | Existing guarded/source-fault lifecycle/identity/manifest tests and C-produced Rust composition | No physical readiness, historical root cause or actuator-stop claim |
| Bounded observation | Saturating counters, no idle-byte inflation, nullable legacy path | RAM facts are not wire timing or an externally usable debugger/analyser interface |
| Shippable software preparation | One targeted review, firmware host gate, one workspace gate and normal/test ESP builds | No hardware open/reset/flash; physical diagnostic exposure and HIL pending |

Use TDD for the real-driver composition, then one independent read-only review
of error fidelity and authority/non-intrusion. Do not rerun whole suites between
checkpoints. Preserve original captures unchanged. Installed gateway remains
the earlier74a60ab source-fault image until a separately approved procedure.

## Record interpretation

The symbol h1_gateway_source_fault_diagnostics is retained only by the
source-fault app. Startup stage identifies runtime init, UART install/config/
pins/flush, CAN install/start or complete. Pending=true means the named call
has not returned; its result is not yet success. Complete means initialization
returned successfully, even though this test image immediately injects Failed;
it is never capture readiness. SDK failure codes survive cleanup unchanged.

Step/read/RX/prepared/write counts saturate rather than wrap or affect the
runtime. Step count is after null/busy/writing guards; read count distinguishes
service reaching the UART adapter from merely entering step. last_read_result
is the most recent SDK byte-count/error (0 idle,-1 error), not a first-error
history. last_receive_result is the last portable-parser result, not a decoded
physical fact. Prepared counts do not imply written/admitted commands.
Write pending brackets the existing UART callback; requested/accepted counts
are local normalized API results, not flushed bytes or peer receipt. An SDK
write error remains normalized to0 by the unchanged existing UART wrapper.
No record field may be used to clear faults or grant scope/control.

Volatile is not an atomic/concurrent snapshot. Only a suitably halted debugger
could inspect these fields as a coherent local record; debugger/safety setup is
not part of this slice. The connected analyser cannot yet read RAM, and the
currently installed image predates this record. Do not run another identical
discovery attempt to try to observe the new software without deploying it.

## Software checkpoint

Initial RED: real-driver composition could not build because the proposed
diagnostic type/API did not exist (log /tmp/cansim-startup-diagnostics-red.log).
This is a missing-observability regression, not reproduction of live silence.
After implementation, focused composition passes runtime rejection, every SDK
startup-stage failure, unchanged cleanup/short-circuit behavior, successful
startup, malformed request, actual encoded Failed reply, idle/error UART read,
saturation and permanently closed zero/short writes. Callback assertions also
observe pending/stage before SDK return. Existing whole-UART-stub lifecycle
targets remain separate and pass unchanged scenarios through null diagnostics.

Firmware host gate PASS:24/24 CTest entries plus helper/manifest/static tests.
Existing real-C/Rust Failed-report composition/replay2/2 PASS. One targeted
read-only review PASS, no actionable findings; only prototype parameter names
and test assertions were clarified afterward, no behavioral production change.
Tests were strengthened for pending callbacks/runtime rejection/read error/
saturation. No HIL.

Verified code checkpoint 6ca0431ffbe93b6bcde20186033787d912d646cc:
final CTest 24/24, existing helper/static/manifest gates, C/Rust composition 2/2,
and cargo xtask check (630 Rust tests, format/lint, 229 Markdown files) PASS.
Both source-fault and normal guarded ESP builds PASS with pinned IDF/config;
both source-bound manifests verify at that checkpoint. ELF inspection shows
a 52-byte h1_gateway_source_fault_diagnostics BSS symbol only in the fault app,
absent from the normal app. No dynamic allocation or GPIO/output was added.

| Profile at 6ca0431 | App SHA-256 | Manifest SHA-256 |
| --- | --- | --- |
| source-fault | 2db81bd010fb6964ca83125b6076ea3c76855a45b9374725c8f6c838698ca266 | 748833247ebda4f77b3711893a11359797cb96e2fe15617dbb8fa606a28c7da7 |
| normal guarded | e6f5654090784049bebd11cc2f7139ef723720fa1ff69cb23d3b5ef170873164 | 32adea9fc4daf558c48d9aba5ef922d4c81445fadd0daf6d441e7c6a9f100e0e |

Logs under /tmp/cansim-startup-diagnostics-: final-gate.log, host-gate.log,
final-ctest.log, composition.log, fault-build.log, normal-build.log,
manifests.log. Delivery [PR #83](https://github.com/floewald/cansim/pull/83);
later receipts are documentation only. Inspect actual Git/PR integration before
new work; changing HEAD invalidates these manifest source identities for flash.

Next decision gate: select/verify a physically unused gateway output pin for a
separate bounded stage observer (or supply an appropriate debugger). No pin is
assigned or configured now. Only after observer preparation/review/build and
fresh operator preflight/authorization may a new diagnostic flash/capture occur.
This checkpoint repairs observability in software; it does not explain or fix
the original silence, grant control or complete on-device fault acceptance.
