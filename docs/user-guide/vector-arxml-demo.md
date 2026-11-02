# Prepare an ARXML / Vector ECU demo on Windows

The separate experimental `cansim-vector` command-line package provides ARXML
inspection, a Cansim-owned single-action definition, encoded preview, software
rehearsal, bounded monitoring and explicitly armed one-shot Vector submission.
The target is a VN1640A with the Vector XL runtime on Windows. It is not yet a
working provider in the native workbench. Software checks do not establish
Windows, driver, real-matrix compatibility or ECU behavior.

Start with the [portable package guide](../../tools/vector-demo/README.md), which
contains installation, the bundled example, actual-file preparation, exact
PowerShell commands and the supported subset. The original ARXML remains
unchanged; no confidential artifact needs to be copied to this repository.

The first laptop trial found three software gaps now covered by the related
[toolkit repair](../plans/windows-toolkit.md#first-laptop-feedback-repair--in-progress):
explicit Python selection during offline setup, honest driver discovery failures,
and private-name-free ARXML compatibility errors. `doctor` checks XL runtime and
configuration discovery without activating a channel; it omits hardware identity.
`devices` retains identity for local selection. Repeated metadata reference paths
remain unsupported with a synthetic two-parser regression, not silently removed.

The user-specific ARXML and ECU function are available only on the work laptop.
The first laptop acceptance is therefore to install the bundle, run rehearsal,
inspect that file and compare one supported command's bytes with the working
CANoe case. A definition needing E2E, counters, NM, diagnostic startup or cyclic
rest-bus behavior needs its own implementation before that ECU can be operated.
No complete CANoe-case compatibility is implied by reading a matrix.

All commands have JSON results/errors and use the same application services.
Offline inspection/preview/rehearsal cannot open a physical endpoint. Physical
control requires exact target selection, the current review token, a fresh
bench declaration and durable intent before one driver submission; no automatic
retry. Driver queue acceptance, observed frames, ECU response and actuator motion
are separate evidence. Native UI and MCP physical integration remain deferred
under VXL2 in the [backlog](../backlog.md#vectorarxml-work-laptop-priority--2026-11-02).

The [slice plan](../plans/vector-arxml-demo.md) records software evidence and
pending Windows/HIL acceptance. Relevant upstream contracts:
[Vector XL Driver Library](https://www.vector.com/en/business-unit/testing-validation-diagnostics/products/network-interfaces/xl-driver-library/),
[python-can Vector interface](https://python-can.readthedocs.io/en/stable/interfaces/vector.html),
[cantools ARXML and encoding](https://cantools.readthedocs.io/en/latest/).
