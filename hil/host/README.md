# HIL host test software

This directory will contain opt-in host-side HIL runners, serial protocol
contract tests, and measurement helpers. It must never be part of the default
unit-test path or require connected hardware.

Its tests check causal frame order/content and documented timing tolerances;
they do not mistake host USB timestamps for deterministic bus time.
