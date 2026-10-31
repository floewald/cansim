# HIL host test software

This directory will contain opt-in host-side HIL runners, serial protocol
contract tests, and measurement helpers. It must never be part of the default
unit-test path or require connected hardware.

## R5 receive-only campaign preparation

`r5_campaign.py` prepares bounded repeated single-owner gateway observations;
import, `--help`, and its offline tests do not contact hardware. It is not a
substitute for fresh preflight or permission. Build the selected
`same-open-diagnostics` example from this source before any independently
approved pilot; record and pin its SHA256 and the selected sigrok executable's
SHA256. `--firmware-manifest` identifies the source-bound R5 image and its
application hash; actual deployed identity remains a separate flash receipt,
not a device readback. The CLI requires explicit `--approved-r5-rx-campaign`,
output, executable paths/hashes, firmware manifest, and analyser bus.address.
The flag is not permission and does not authorize physical work by itself.
For the explicit R6 diagnostic build select `--profile r6` and an R6 manifest;
the same owner uses schema3 on an eligible failure. The default `r5` refuses
an R6 manifest and vice versa. This checks the bundle, not device readback.

Each attempt is a separate 15s/2MHz eight-channel capture paired with one R5
receive-only observer. D4/blue GPIO33, D5/green EN, D6/grey GPIO26 and
D7/purple GPIO32. Require transfer receipts, the complete 30M sample archive,
channel order, GPIO26 activity, no GPIO32 high, valid serial export, a clean
Stop, nonzero frames, and an admitted frame within 1s host time of Stop.
Stop immediately on first failed or uncertain attempt; preserve the originals.
The host freshness check depends on periodic ECU traffic; it is not suitable for
an otherwise quiet bus. It is not a wire-clock, watchdog, root-cause, or
actuator-safety claim. Gap checks cannot exclude narrow missed events or bad
probe contact; analyser segments have gaps and are not continuous coverage.

One hour is a planned admission window, not a hard bound on OS calls, export,
or final evidence analysis. At most200 attempts, 30M samples each, and initial
8GB free space are required; each attempt rechecks500MB remaining. Outputs are
create-new children of ignored `hil/artifacts`. Observed GPIO-only failures
are evaluated after the observer closes: no same-open diagnostic query is
possible for those observations, and the script never reopens to manufacture
one. An analyser exit during an in-flight observer is recorded but does not
cancel that serial owner, which may still issue its normal Stop. No next
attempt starts. A serial timeout leaves its owner alone and stops the campaign. Read
`campaign.jsonl`, per-attempt `process.jsonl`, source logs, serial diagnostics
and raw waveform rather than assuming a successful exit proves health.
The one-hour campaign requires a separately approved short HIL pilot first;
the capture during the preceding flash was incomplete despite exit zero.

Offline checks: `python3 -m unittest discover -s hil/host/tests -p 'test_r5_campaign.py'`
and `cargo test --offline --manifest-path hil/firmware/rust-gateway/Cargo.toml --example same-open-diagnostics --test same_open_observer`.

The software-only `analyser-tools` helper checks executable locations or opens
the inspected PulseView version with global scan/session restoration disabled.
It prefers `target/cansim/sigrok-prefix/bin/` automatically, then PATH; explicit
environment overrides take priority and never silently fall back:

```sh
bash hil/host/analyser-tools check
bash hil/host/analyser-tools demo
```

`check` executes neither frontend; `demo` selects generated input only. `empty`
also starts without discovery, but later GUI device selection is an explicit
operator action, not authorized by launching it. See the
[beginner guide](../docs/logic-analyser-getting-started.md).

Focused regression, using fake executables and no hardware:

```sh
bash hil/host/tests/analyser-tools-contract.sh
bash hil/host/tests/analyser-offline-contract.sh
```

The second command requires the prepared native CLI, generates UART data and
verifies decoding plus `.sr` save/reopen without hardware. See the
[Mac setup receipt](../docs/sigrok-macos-setup.md); neither test proves physical
capture or Cansim's startup repair.

HIL tests check causal frame order/content and documented timing tolerances;
they do not mistake host USB timestamps for deterministic bus time.

## Prepared bounded analyser-opening gate

`analyser_readiness.py` is a pure current-run log classifier.
`analyser_opening_gate.py` uses it in the one-shot normal-image supervisor,
replacing the saved runner's blanket `failed` substring decision. Both modules
are inert when imported or executed as scripts; there is no hardware CLI/default
entry point. A fresh approved wrapper must explicitly call `run(root, repo)`
once with a new local evidence directory, record source/tool hashes and enforce
the selected bench preflight. This is preparation, not permission to open ports.

The classifier accepts a missing first FX2 firmware search path only after a
matching filename opens and firmware upload completes, before transfer receipts.
An unresolved fallback waits only within the original host-time window. Genuine
errors, malformed/non-completed/zero-byte transfers, exited capture, oversized
log or a missed deadline refuse. At least ten completed nonzero transfers plus
logic data are still required between2and5host seconds; the supervisor rechecks
the clock and capture exit immediately before one receive-only helper launch.
These accumulated receipts do not qualify live task progress or align clocks.

The existing25s/2MHz capture, pinned executable hashes, exact gateway0001-only
helper arguments, serial-owner refusal, create-new attempt journal and no-retry
behavior remain. Only the owned analyser child may be terminated at its35s
deadline; an uncertain helper is reported, never killed/reopened.

Focused final gate (standard Python library only, fake processes/time):

```sh
python3 -m unittest discover -s hil/host/tests -p 'test_analyser_*.py'
```

The focused tests cover the fallback regression, closest invalid paths/failures,
partial lines, transfer errors, readiness/deadline limits, actual classifier
through supervisor admission, one helper, busy owner, attempt reuse and child
ownership. No installed analyser, serial device or waveform is required.
See the [repair receipt](../fixtures/workspace-analyser-check-2026-10-25.md#offline-readiness-repair).

## Prepared single paired check

`paired_analyser_check.py` now connects that supervisor to the versioned offline
`analyser_pair_verification.py`. It requires an explicit approval flag and a new
child directory under `target/cansim`, records source revision/dirty tracked
files/source hashes and the installed-image basis, and preserves a failure
receipt on an incomplete attempt. The pinned analyser/helper binaries remain
checked by the supervisor. Import, `--help` and offline tests open no hardware.

Only after fresh confirmation of gateway0001/ECU6, isolated500k/shared GND/
termination, servo absent/unpowered, same eight probes, PulseView closed and
free ownership may the selected one-shot procedure invoke:

```sh
python3 hil/host/paired_analyser_check.py --approved-single-rx-check --output target/cansim/NEW-APPROVED-ATTEMPT
```

That flag records the chosen invocation, not operator permission by itself.
There is no retry/reset/flash/Arm/ECU action, and no automatic run is part of
software preparation. This is the prepared macOS bench profile, not Windows/
Linux hardware acceptance or a portable replacement for ownership checks.

Final verification retains the original analyser's broad concern list alongside
typed source classification; it never clears warnings to satisfy the old
verifier's empty-list assertion. It separately requires a successful single
helper/capture completion, all50M samples at2MHz, clean source transfers,
finished/untruncated I/O diagnostics, exact Discover1/Start99/Stop100 requests,
nonzero frames and confirmed Stop without faults/omissions. Both file-only UART
decodes must equal the original retained host bytes with no warnings/stderr.
The saved waveform analyser remains source-hash-pinned and runs with Python
optimization explicitly disabled so its metadata assertions cannot disappear.

The24offline tests include real verifier/wrapper composition, final-source near
misses, bad bytes/Stop/requests, source identity and optimized-parent metadata
guards. They require no saved physical trace or installed analyser. A separate
offline replay of the original successful pair additionally checks the real
prepared UART decoder; see the [receipt](../fixtures/workspace-analyser-check-2026-10-25.md#paired-wrapper-and-final-verification-preparation).
Original scripts/logs are unchanged. The subsequent separately approved
[physical run](../fixtures/paired-gateway-deadline-2026-10-25.md) reproduces the
handshake deadline, not a confirmed watchdog reset. It remains failed; no retry
or successful-verification override is performed. The observer may retransmit
bounded Discover/Start requests inside one opening: “no run retry” does not mean
one wire transmission. Successful acceptance still requires the exact three
Discover/Start/Stop requests specified above.
