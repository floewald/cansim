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
