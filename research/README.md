# Local upstream research workspace

`upstream/` is intentionally excluded from Cansim's Git history. It may contain
shallow, read-only clones of public projects studied for workflow, architecture,
test-fixture and licence lessons.

These clones are not dependencies, vendored source, or permission to copy code
or assets. The current inventory and findings live in
[open-source landscape](../docs/discovery/open-source-landscape.md).

## Current local inventory

These shallow clones were fetched on 2026-09-29. They are local research
material only; the revision records make a future finding reproducible.

| Directory | Upstream | Revision |
| --- | --- | --- |
| `upstream/busmaster` | `rbei-etas/busmaster` | `de29ec1` |
| `upstream/savvycan` | `collin80/SavvyCAN` | `2f683fd` |
| `upstream/cantools` | `cantools/cantools` | `28ba239` |
| `upstream/canmatrix` | `ebroecker/canmatrix` | `2d0ebfd` |
| `upstream/can-utils` | `linux-can/can-utils` | `cbbad5e` |

The first code scan supports these focused follow-ups:

1. Inspect SavvyCAN's connection-manager, frame model, DBC and graphing
   boundaries for ideas, while preserving Cansim's inward adapter direction.
2. Use `cantools` and `canmatrix` test fixtures as possible *external oracle*
   inputs for the first import/decode acceptance cases; do not couple the Rust
   engine to Python by accident.
3. Treat the small `can-utils` programs as separate future SocketCAN port
   capabilities, not as one monolithic hardware integration.

To refresh the selected sources:

```text
git -C research/upstream/busmaster pull --ff-only
git -C research/upstream/savvycan pull --ff-only
git -C research/upstream/cantools pull --ff-only
git -C research/upstream/canmatrix pull --ff-only
git -C research/upstream/can-utils pull --ff-only
```
