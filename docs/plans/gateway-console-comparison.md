# Equivalent UART checking for console A/B

Compare the preserved console-off R6 guarded image `35cb8f4` with the
panic-UART image `d86dacf`. Both already have GPIO/RTC breadcrumbs and split
UART substages; the observed sdkconfig difference is console selection and its
derived options, not evidence of timing equivalence. Neither profile changes
watchdog settings. Keep protocol, host, analyser, TX reset-text detection and
stop-on-detected-fault rules the same. Only an individually approved flash and
pilot can precede an approved bounded receive-only campaign.

| Claim | Evidence | Near miss / gap |
| --- | --- | --- |
| Both R6 selections scan full-segment TX | fake-process composition and existing reset trace, focused host tests | decoder error or detected reset stops; unprinted faults and gaps remain |
| Image identity preserved | source-bound manifests, config and image hashes | physical identity requires current flash receipt; no timing equivalence claim |

Changing console configuration can affect initialization and scheduling.
One fault versus 200 passes suggests a lead but cannot establish causality or
independence. Do not disable watchdogs or automatically retry a fault. No
servo/motor commands, physical action or capture is authorized by this plan.
AI/API impact: no product capability change; receipts remain structured and
physical permissions unchanged.

## Offline checkpoint

The campaign now applies the same TX scan to `r6` and `r6-panic` while
retaining distinct manifest/profile selection. Focused fake-process tests
require both profiles to reject a decoded reset, alongside decoder and
signature near misses. All 38 HIL host tests and the docs gate pass; a
targeted independent review passed. These checks do not access hardware.
The preserved console-off image is source-bound at 35cb8f4; the console-on
image and completed 200-attempt run remain untouched. The full
`cargo xtask check` gate passed; fresh operator preflight is still required.
