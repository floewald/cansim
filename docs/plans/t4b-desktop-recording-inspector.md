# T4b: desktop recording inspector

## Outcome

The desktop opens one injected, pre-created private virtual recording fixture
through an application-owned opaque inspection ID. It renders finalized versus
unclean status, bounded typed evidence rows, health facts and a selected-fact
inspector without exposing a path, reader cursor, replay or send capability.

## Deliberate scope

The only UI action is **Open development recording fixture**. Its fixed path is
provided to the backend at startup/test construction. A developer creates the
fixture beforehand with the existing CLI demo. Missing input is an explanatory
error; the desktop does not browse, create, repair, delete or choose files.

The status banner must distinguish:

- `Private v1 · virtual recording · read-only`;
- `Finalized`—private-writer finalization/integrity only;
- `Unclean verified prefix`—no missing-tail facts inferred or synthesised;
- `Source fidelity: virtual logical capture only`—not physical-bus completeness.

Health facts are regular typed evidence rows. Any health summary says it covers
the loaded page only.

## Evidence matrix

| Claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| Desktop opens only the injected fixture through an opaque ID. | Application workspace and Tauri-command tests. | No UI/Tauri command accepts path or cursor; unknown ID rejects. | Arbitrary-path/file-picker trust and workspace configuration. |
| Finalized and unclean states remain visibly distinct. | Finalized/unclean workspace and DTO tests. | Unclean never says complete. | Universal crash/power-loss guarantee. |
| Typed frame/lifecycle/health facts remain in source order. | Traversal/DTO tests covering Classic, FD and every health family. | Health is not collapsed into generic error text. | Physical capture completeness. |
| Inspection is passive. | Existing reader tests and command-surface inspection. | No send/run/replay operation exists. | Replay-as-simulation. |

## Non-goals

No arbitrary path, persistent workspace, artifact mutation, export, replay,
DBC/ARXML decode, chart, topology reconstruction, indexing/search, public
format, hardware, or physical capture claim.
