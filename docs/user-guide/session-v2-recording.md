# Record and inspect a finite gateway-v2 software session

The first RX-v2 archive saves a **closed, bounded receive receipt**, including
original serial reads, attempted writes, bootstrap/rejected packets, framing
errors, typed admission and final capture state. It is independent of the UI.
This first CLI path uses the synthetic actual-C fixture; it opens no serial
port and sends no physical CAN. Hardware export is not enabled by these commands.
Two modes are available: post-close `--archive` and incremental `--record`.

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

## Incremental recording during the software demo

```sh
recording_dir="$(mktemp -d /tmp/cansim-v2-stream.XXXXXX)"
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- \
  --demo --record "$recording_dir/demo.csrs"
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- \
  --inspect "$recording_dir/demo.csrs"
```

The demo appends settled original evidence after each owner operation, starting
with Discover. Each acknowledged entry has passed read-back and file sync;
offline readers can open the verified prefix before capture Stop. Source close
and explicit recording finish remain separate. `--archive` and `--record` cannot
be combined. Neither is enabled with hardware options in this checkpoint.

The stream has a distinct private schema and a `demo.csrs.pending` sidecar until
finish succeeds. Keep both files together while unfinished; do not delete the
sidecar to make a failed run appear completed. Drop/failure does not finish.
Even a fully written terminal receipt is hidden while that marker exists.
A storage refusal latches the writer: no append/finish retry is allowed. A
recovered complete entry can have been written without being acknowledged;
integrity recovery alone cannot prove the original sync or application receipt.

## Interpreting the result

- `Finalized` means this private archive's complete indexed integrity chain and
  terminal receipt verified. It does **not** mean the capture was healthy.
  Inspect `state`, `stop_confirmed`, `first_fault` and omission counts separately.
- `Incomplete` means the verified entries ended without a terminal receipt, or
  a stream's pending marker still blocks completion despite a valid footer.
- `Damaged` means a partial, invalid, reordered or trailing entry was found.
  Only records before the first failure are returned; no terminal capture
  summary is invented. CLI inspection prints the verified prefix and exits
  unsuccessfully for either unfinalized disposition.
- Unsupported schema or invalid header is an open error, not an empty recording.
- Ready is historical receive evidence, never current control authority. Host
  and device clocks keep their original meanings; they are not interchangeable.

The `--archive` path provides no durability during capture. The incremental
`--record` path acknowledges saved entries, but uses synchronous per-entry I/O
and is only a low-rate software tracer, not a background high-rate worker.
A writer success reports read-back and file-sync success only, not directory-entry or universal
power-loss protection. Offline integrity checks cannot prove that a previous
writer's sync succeeded. It retains at most 8192 records, bounds each entry to
4096 bytes, detail strings to 256 bytes and the whole file to 4 MiB. It is not
hardware-integrated recording, a complete guarded command audit, long-duration
capture, public export or UI integration. Legacy v1 recordings remain separate.
See the [archive plan](../plans/session-v2-rx-recording.md) and the
[incremental plan](../plans/session-v2-incremental-recording.md).
