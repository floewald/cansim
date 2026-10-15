# Inspect a finite gateway-v2 session offline

The first RX-v2 archive saves a **closed, bounded receive receipt**, including
original serial reads, attempted writes, bootstrap/rejected packets, framing
errors, typed admission and final capture state. It is independent of the UI.
This first CLI path uses the synthetic actual-C fixture; it opens no serial
port and sends no physical CAN. Hardware export is not enabled by these commands.

From the repository root:

```sh
archive_dir="$(mktemp -d /tmp/cansim-v2-archive.XXXXXX)"
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- \
  --demo --archive "$archive_dir/demo.csra"
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- \
  --inspect "$archive_dir/demo.csra"
```

The output labels the source `SyntheticCFixture`, lists Report/Ready, admitted
evidence and Stop/Stopped, and shows the historical capture receipt. The archive
destination must not already exist; saving never replaces an earlier file.
`.csra` is only a convenient filename, not a public interchange format.

## Interpreting the result

- `Finalized` means this private archive's complete indexed integrity chain and
  terminal receipt verified. It does **not** mean the capture was healthy.
  Inspect `state`, `stop_confirmed`, `first_fault` and omission counts separately.
- `Incomplete` means the verified entries ended without a terminal receipt.
- `Damaged` means a partial, invalid, reordered or trailing entry was found.
  Only records before the first failure are returned; no terminal capture
  summary is invented. CLI inspection prints the verified prefix and exits
  unsuccessfully for either unfinalized disposition.
- Unsupported schema or invalid header is an open error, not an empty recording.
- Ready is historical receive evidence, never current control authority. Host
  and device clocks keep their original meanings; they are not interchangeable.

This post-close archive provides no durability during capture. A writer success
reports read-back and file-sync success only, not directory-entry or universal
power-loss protection. Offline integrity checks cannot prove that a previous
writer's sync succeeded. It retains at most 8192 records, bounds each entry to
4096 bytes, detail strings to 256 bytes and the whole file to 4 MiB. It is not
live/incremental recording, a complete guarded command audit, long-duration
capture, public export or UI integration. Legacy v1 recordings remain separate.
See the [implementation plan](../plans/session-v2-rx-recording.md).
