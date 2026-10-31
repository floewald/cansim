# Gateway panic UART diagnostic

Prepare a separately selected guarded R6-feature firmware with the IDF panic
console on UART0. The existing binary protocol shares this UART: panic text is
unframed and may invalidate the active session; raw UART/analyser evidence must
be preserved and the campaign stops on a detected fault or uncertain evidence.
Normal images keep the
console disabled. Do not alter watchdog timing, actuator authority, retry or
control behavior. This is a diagnostic experiment, not a root-cause fix.

| Claim | Evidence | Limits / near miss |
| --- | --- | --- |
| Only explicit guarded R6 build enables panic UART | config/build option tests, final SDK config and source-bound manifest | wrong profile/console rejected; no HIL proof |
| Panic text and binary evidence remain separate | unchanged bounded serial/analyser capture plus full-segment UART scan for named panic/reset signatures | bootstrap framing can be tolerated; data can precede serial open or overflow bounds; not all panics have known signatures |
| Campaign selects the exact profile | manifest validation and tests for legacy/new mismatch | first validated pilot and physical preflight remain mandatory |

ESP-IDF may hard reset without running its panic handler. Startup or panic
logging shares the serial bridge and may change scheduling. No logging output,
core dump, watchdog cause, one-hour coverage, or reliable reproduction is
guaranteed. No UART core dump is included; bounded panic text is the tracer.
The full-segment TX scan runs after the owner closes, refuses decoder warnings
and known panic/reset signatures, and includes the tail outside host ownership.
It may false-positive on binary payload and cannot detect absent, corrupted,
unknown, unprinted or lost text. Segment gaps and OS/device failures remain
outside coverage. On decoder error the campaign stops as inconclusive.

AI/API impact: no product capability change; the existing opt-in HIL tools
produce structured receipts and gain no physical authority. Inspect image
identity and require fresh topology and operator permission before flash or
capture. A one-hour run stops on the first detected fault or uncertain evidence
and requires a valid pilot.

## Offline evidence

Explicit `--panic-uart` requires guarded breadcrumbs and raw substages, isolates
the Cargo target, checks the generated UART0/115200 and unchanged watchdog
configuration, and records the selection in the manifest. `r6-panic` campaign
selection requires that exact profile. The SDK defaults file is included in
source hashing; the Python used for image conversion is the one recorded by
the SDK CMake build. These are local provenance checks, not a security boundary.

Eight build-tool tests and 36 host tests passed; the real earlier watchdog
capture was rejected offline by its decoded `rst:0x` signature. An independent
review identified the originally ignored defaults and tolerant bootstrap; the
source-hash and TX scan regressions cover those findings. The separate dirty
development build `hil/artifacts/panic-uart-development-20261031b/` produced
the expected SDK config and image but is not deployment-authorized or
source-bound. `cargo xtask check` passed; hardware remains untouched.
