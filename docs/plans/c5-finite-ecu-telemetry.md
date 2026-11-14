# Finite C5 ECU telemetry fixture

Base: synchronized main `5ede414` (PR153), branch
`codex/c5-finite-ecu-telemetry`. Continue the agreed telemetry-first batch with a
separate synthetic ECU fixture, not general cyclic simulation or actuator control.
No flash or physical run in this software outcome. Gateway capture is already
available as an explicit wire3 image; product background/UI/MCP remains next.

## Bounded behavior

Explicit `ecu --telemetry` image, CAN inactive at boot, unchanged GPIO4/5 and
500k/2M. Fresh identity-bound PREP creates one five-second window per boot; GO
explicitly starts at most twenty fixed FD64/BRS frames on standard ID 0x512.
No traffic is started by capture, USB opening or a status query. Wait at least
100 ms between application submissions and for the prior controller completion;
no catch-up burst, retransmit, arbitrary ID/payload or second GO/window.

Payload is synthetic: version 1, kind 3, nonzero session sequence u32 LE, value
u16 LE, sample index 0..19, then deterministic index-dependent bytes through byte
63. All twenty exact payloads are known before GO and can be durably authorized
as one finite batch. Completion, controller admission, observed bus frames and
recorded receive facts remain distinct. Node/frame/callback storage lasts for the
boot, including uncertain shutdown; watchdogs remain enabled.

Profile-specific fault decision: any controller error, missing/failed completion,
clock regression, expiry, revocation or ambiguous write stops new fixture
submissions without retry. It cannot cancel already controller-admitted work.
An atomic gate linearizes software reservation against closure. One reserved
call may reach the SDK after closure; `reserved`, SDK `admitted` and `completed`
are separate facts. No hard bus-silence guarantee follows from revocation.
This applies only to the finite non-actuating fixture, not general simulation.
Host authorization must be durably written before PREP/GO; optional capture
recording failure is separate and cannot fabricate TX completion. A host helper
must validate the exact profile/role/boot/image and preserve outcomes/cleanup.

## Acceptance

Red-first portable policy tests: inactive, exact twenty packets, pacing, pending
completion, duplicate/failed completion, expiry equality, time regression and
one-use latch. Actual firmware with pinned SDK types and deterministic fakes:
no boot TX, exact payloads/count, expiry/startup/TX/disable failures; retain static
buffers and no retry. C-produced payload fixture agrees with the host's
preauthorization payloads. Host fake tests deny missing/mismatched identity and
audit failure before mutation; late failures retain earlier receipts. Existing
bench/monitor tests remain unchanged. Pinned cross-build and required watchdogs,
one named authority/lifetime review, final core/docs gate. No HIL claim.

AI/API: this is a commissioning fixture with a finite audited command boundary,
not a hidden product AI transmit route. Shared application capture and upcoming
background provider remain the only gateway receive path. Product integration
must preserve explicit physical selection and authority; virtual remains default.

## Resume

Implement this fixture and audit helper, then integrate and continue the common
host background/desktop/API path. Only then prepare a separately described
bounded physical capture with current roles, ports, wiring and ownership.

## Software evidence

Portable policy/fixture tests pass in the 39-case CTest suite; strict C plus
ASan/UBSan produce the exact checked-in twenty-frame fixture. Nineteen scenarios
execute the actual SDK application with pinned TWAI types under sanitizers,
including wrong/duplicate/missing completions, SDK failures/late returns, clock
regressions, UART uncertainty and the atomic reservation/closure races. Ten host
runner tests cover exact authorization, fsync failure, identity changes, lost
PREP, post-GO fault, preserved audit failure and old-runner rejection. Four build
profile tests and the existing ten bench-runner regressions pass.

One bounded actual-diff review found a check-to-submission race. Red regression
`/tmp/c5-telemetry-gate-red.log` preceded the atomic CLOSED/RESERVED repair.
The reviewer passed inspection-only closure without independently rerunning
checks. UART uncertainty also has a red-first regression. Full core and docs gates pass; logs are `/tmp/c5-telemetry-core-gate.log`,
`/tmp/c5-telemetry-firmware-tests.log`, `/tmp/c5-telemetry-host-tests.log`,
`/tmp/c5-telemetry-ctest.log` and `/tmp/c5-telemetry-build-final.log`.

Pinned ESP-IDF v5.5.5 cross-build passes, retaining interrupt/task watchdogs.
ECU telemetry application image is 217664 bytes, SHA256
`83cec284f8731148a9bc3da0f2d6f590c856c633c5e19bf77b72eba5be27cac8`.
No image was flashed, no port opened, no physical exchange performed. Hardware
still carries the earlier reference bench image. The Classic CAN incident is
not resolved by these offline results.
