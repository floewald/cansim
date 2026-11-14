# Feature decisions and external gates

Updated 2026-11-15. The virtual engine, native desktop and MCP are implemented;
there is no remaining decision blocking a first desktop scaffold or motor tracer.
Use the [capability map](../product/capability-and-decision-map.md) for supported
profiles and the [backlog](../backlog.md) for priority. This dashboard lists
choices only when they affect a forthcoming feature.

## Existing choices to reuse

- Rust core, typed protocol boundaries, immutable facts and deterministic
  scheduling: [ADR index](../adr/README.md) and
  [simulation contract](../architecture/simulation-contract.md).
- Tauri/React is the implemented native workbench. Performance and platform
  validation remain open; selecting a replacement shell is not current work.
- Python generates bounded validated definitions/panels; it is not arbitrary
  code automatically executed from an imported project or ticket.
- Shared desktop/standalone MCP modes, scoped access, background recording jobs
  and inert saved capture policies already exist. Extend their contracts instead
  of reopening basic transport/authority choices.
- Recording has multiple implemented profiles. Select the fitting existing
  service for a new source; do not imply that every profile records every run.
- ARXML/DBC and ASC/BLF have explicit bounded profiles; broader support is not
  implied. Imported Vector artifacts stay separate from owned configuration.

## Resolve when the feature is selected

| Choice / prerequisite | Needed for | Concrete next decision |
| --- | --- | --- |
| Configured-run ownership and recording integration | Shared live configured UI/MCP run and saved evidence | Select the existing owner/recording seam; preserve identity, job and error semantics in a slice plan. |
| Scenario schema and behavior limits | User-defined ticket regressions | Choose a bounded set of stimulus/fault/assertion operations, timing and verdict rules; reject ambiguity rather than execute prose. |
| Workload and storage budget | Performance and soak acceptance | Declare rates/bursts, retention and loss criteria; separate software load from physical acceptance. |
| Live Jira site/profile/auth | JIRA2 | Cloud versus Data Center, credentials/callback storage, data-sharing and explicit publication/uncertainty behavior. |
| Distribution profile | Clean-machine installation | Target OS/build signing/version compatibility, app plus MCP companion/examples, client registration and upgrade behavior. |
| Real external artifacts | Broader CANoe/ARXML/BLF/MF4 compatibility | Select versions/content and lawful fixtures; distinguish inspection, lossy export and executable behavior. |
| Vector device/SDK/Windows | Professional provider | Inventory exact interface/piggybacks, driver/licence and capabilities; receive first, separately scoped active operation. |
| Additional simulation fidelity or runtime scripting | A demonstrated unmet engineering case | Justify arbitration/load modeling or runtime callbacks against current deterministic native behaviors; no universal-frame or own-language project by default. |
| New physical profile | C5 active operation, LIN or servo | Define current target, capabilities, authority and acceptance; fresh bench checks remain mandatory. |

These gates do not block unrelated virtual work. No current account or hardware
access is inferred from their presence. Historical foundation questions are
preserved in [the decision archive](foundation-decisions-history-2026-11-15.md);
resolved contracts live in their owning ADR/architecture documents.
