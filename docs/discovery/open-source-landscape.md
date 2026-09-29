# Open-source CAN landscape: first-pass findings

## Purpose and boundary

This is a workflow and architecture study, not a code-reuse decision or a
feature-comparison promise. The sources below were inspected on 2026-09-29.
Before copying code, shipping a derived asset, or depending on a project, make
a component-level licence and maintenance decision.

## Findings

| Project | What it is useful for | What Cansim should learn | Boundary |
| --- | --- | --- | --- |
| [BUSMASTER](https://github.com/rbei-etas/busmaster) | A Windows-oriented open-source workbench for simulation, analysis and testing of CAN; its documentation exposes familiar trace, signal graph, filter, transmit, replay, node simulation and diagnostics workflows. | A workbench should make trace, signal graphics, simulation setup, databases and diagnostics independently visible but connected by selection. | Treat as a workflow/UI reference only. The repository declares GPL-3.0 and contains additional third-party material and licences. Do not copy code or assets. |
| [SavvyCAN](https://github.com/collin80/SavvyCAN) | A Qt cross-platform tool focused on capture, visualization, reverse engineering and debugging. It supports multiple capture/log formats, multiple interfaces and DBC loading. | Preserve raw evidence while enabling a rapid path from frames to graphable values; multi-interface support belongs behind adapters, not in the UI. | Treat as a capture/analysis UX reference. Its README reports Qt/QtSerialBus dependencies and included third-party components; verify the exact licence and attribution status before any reuse. |
| [can-utils](https://github.com/linux-can/can-utils) | SocketCAN command-line programs including `candump`, `cansend`, `canplayer`, `cangen`, `cansequence` and `cansniffer`. | Keep hardware responsibilities narrow: capture, safe explicit send, replay, sequence checking and logging are separable commands/ports. `candump`-style logs are a good future interchange fixture. | Linux/SocketCAN only; it cannot be Cansim's cross-platform adapter strategy. Inspect per-tool SPDX/licensing before reuse. |
| [cantools](https://github.com/cantools/cantools) | Python tooling that parses DBC, KCD, SYM, ARXML 3/4 and CDD, and encodes/decodes messages and signals. | The first imported-definition slice should expose a stable internal message/signal model, explicit bit/byte order, scaling and units, then project it into trace and graphics. | MIT licensed, but it is Python. It is a valuable oracle/fixture generator or optional sidecar, not a reason to make the Rust core depend on Python. |
| [canmatrix](https://github.com/ebroecker/canmatrix) | Python conversion library/tool for communication matrices including DBC, BUSMASTER DBF, ARXML, FIBEX and LDF. | Imported artifact conversion/normalization should be separate from Cansim-owned workspace configuration. Its format breadth is useful for interoperability test fixtures. | BSD-2-Clause. ARXML export is explicitly described as basic; do not infer full AUTOSAR semantic coverage. Treat as a fixture/conversion reference until a deliberate dependency decision. |

## Decisions supported now

1. Keep the native workbench layout: linked trace, graphics, simulation,
   database/signal browser and diagnostics panes are an appropriate direction.
2. Keep the current UI wording honest: the motor view contains fixture
   interpretations, not imported ARXML signals.
3. Prioritize a small import/decode vertical slice next: one named DBC or
   anonymised ARXML fixture, decoded raw frame, signal browser entry and linked
   graph. Use virtual data; do not couple it to ESP32 bring-up.
4. Design a future SocketCAN adapter as one external adapter, never as the
   canonical CAN engine or a cross-platform requirement.

## Questions before a dependency or reuse decision

- Which artefact formats and ARXML profile/subset does the eventual target
  require? Real anonymised input must define this.
- Can a Rust parser meet the required subset, or is a separately versioned
  Python conversion boundary acceptable?
- Which log interchange format earns an explicit compatibility profile first:
  ASC, BLF, candump text, or another format?
- Which existing UI interaction is worth reproducing after observing real
  engineering work: trace filtering, graphics selection, transmit setup, or
  simulation topology?

## Sources

- [BUSMASTER repository](https://github.com/rbei-etas/busmaster) and its
  [hardware-support matrix](https://github.com/rbei-etas/busmaster/wiki/Hardware-support).
- [SavvyCAN README](https://github.com/collin80/SavvyCAN/blob/master/README.md)
  and [project overview](https://www.savvycan.com/).
- [can-utils README](https://github.com/linux-can/can-utils/blob/master/README.md?plain=1).
- [cantools repository](https://github.com/cantools/cantools) and
  [documentation](https://cantools.readthedocs.io/en/stable/).
- [canmatrix repository](https://github.com/ebroecker/canmatrix) and
  [ARXML conversion options](https://github.com/ebroecker/canmatrix/blob/development/src/canmatrix/cli/convert.py).
