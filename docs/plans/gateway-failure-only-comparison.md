# Gateway RTC progress-write comparison

Compare the existing panic-UART/full RTC profile (`d86dacf`) with a new
panic-UART/failure-only profile. The latter suppresses routine Entered and
Completed RTC publications while retaining boot initialization and handled
Failed publication, GPIO32/33 markers, GPIO26 witness, UART substages, schema3,
and the configured watchdogs. It deliberately loses the last routine stage on
an unhandled watchdog: the retained boot entry must not be read as its last
executed stage. Code layout and timing can still change; this is an experiment,
not a diagnosis or proof that exactly one machine instruction changed.

Acceptance before any physical work: test normal versus failure-only policy,
including Failed; reject profile/manifest mismatches in the campaign; require
the same full-segment TX scan, waveform and stop conditions; run image build
checks and compare generated SDK configuration and relevant source inputs to
the existing panic-UART baseline. Record the new source-bound image and hashes.
Host and firmware tests do not establish physical timing or behavior. A later
bounded HIL attempt requires current wiring/ownership preflight and explicit
scope; do not reflash or retry a fault automatically.

| Claim | Evidence | Nearest gap |
| --- | --- | --- |
| Routine progress is skipped, handled failure is still retained | policy truth table and boot-to-failure journal composition, including frozen second failure | simulated journal, not power/reset or device timing proof |
| Campaign requires the intended profile and same UART scan | manifest mismatch tests and fake-process reset detection | malformed/unprinted resets and capture gaps remain |
| SDK configuration is unchanged | byte comparison against `d86dacf` generated sdkconfig | compiler layout and timing may change |

Read-only targeted review found no profile mismatch and requested the journal
composition regression above. GPIO32 high alone does not prove a committed RTC
entry. No HIL run is implied by an offline pass.

AI/API impact: diagnostic-only CLI and structured run receipts; no product
capability or physical authorization change. Actual reset survival, electrical
behavior, and the historical root cause remain outside offline acceptance.
