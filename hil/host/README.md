# HIL host test software

This directory will contain opt-in host-side HIL runners, serial protocol
contract tests, and measurement helpers. It must never be part of the default
unit-test path or require connected hardware.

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

The13tests cover the fallback regression, closest invalid paths/failures,
partial lines, transfer errors, readiness/deadline limits, actual classifier
through supervisor admission, one helper, busy owner, attempt reuse and child
ownership. No installed analyser, serial device or waveform is required.
See the [repair receipt](../fixtures/workspace-analyser-check-2026-10-25.md#offline-readiness-repair).

Original saved scripts/logs remain unchanged. A future paired-check wrapper must
also use the typed classifier for final source assessment while retaining raw
concerns: the old byte verifier asserts that the old analyser's broad concern
list is empty, so it cannot be reused unchanged for a firmware-search fallback.
Keep full sample/transfer/byte-equality/Stop checks; do not erase a concern list
to make that assertion pass. No new paired wrapper or physical repeat is part
of this software-only checkpoint.
