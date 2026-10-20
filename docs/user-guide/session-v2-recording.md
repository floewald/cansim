# Record and inspect a finite gateway-v2 software session

The first RX-v2 archive saves a **closed, bounded receive receipt**, including
original serial reads, attempted writes, bootstrap/rejected packets, framing
errors, typed admission and final capture state. It is independent of the UI.
The demo commands below use the synthetic actual-C fixture; they open no serial
port and send no physical CAN. Separately authorized receive-only hardware
recording is prepared in the [HIL procedure](../../hil/docs/session-v2-rx-cli.md#finite-receive-recording--separately-authorized).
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

The demo now uses one background RX owner and an independent bounded storage
worker. Settled original evidence is submitted directly after each owner
operation, starting with Discover, never from the display cache. Queue submission
is not persistence. Each acknowledged entry has passed read-back and file sync;
offline readers can open the verified prefix before capture Stop. Source close
and explicit recording finish remain separate. Output reports submitted and
acknowledged records plus file finalization independently from capture health.
`--archive` and `--record` cannot be combined. Hardware accepts only `--record`
with all the existing explicit receive preflight options, not `--archive`.

The stream has a distinct private schema and a `demo.csrs.pending` sidecar until
finish succeeds. Keep both files together while unfinished; do not delete the
sidecar to make a failed run appear completed. Drop/failure does not finish.
Even a fully written terminal receipt is hidden while that marker exists.
A storage refusal latches the writer: no append/finish retry is allowed. A
recovered complete entry can have been written without being acknowledged;
integrity recovery alone cannot prove the original sync or application receipt.

## Interpreting the result

### Inspect a bounded record page remotely

```sh
cargo run --locked -p cansim-esp32-serial --example session-v2-rx-bench --offline -- \
  --inspect "$recording_dir/demo.csrs" --from-record 0 --limit-records 20
```

Both range flags must be supplied together; page size is 1..256. Follow the
reported `next` offset for the next page. Offsets are zero-based **record**
positions, not CAN-frame numbers: reads, writes, bootstrap and admission are
separate records. An offset beyond the verified prefix returns an empty page.
Each page reports the whole verified-prefix count, source, recovery and original
terminal receipt. Damage after the selected range still prevents Finalized.
No file is modified, and no serial port is opened.

This reader keeps only the selected page plus bounded parsing buffers. It still
scans the entire finite file on every call; it is not an indexed time-range
query or the future long-running recording container. Use stable files; atomic
snapshots against concurrent filesystem changes are not promised. Inspection
without range flags retains the existing complete finite output.

### Completion and capture health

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

### Open a saved guarded recording in the desktop app

For an attempt retained by the **current native app process**, use the Operate
gateway monitor's **Saved recording inspector**:

1. Select **Record traffic from Connect** before the explicitly authorized
   connection. Without that choice there is no traffic file to inspect.
2. After capture, use **Stop capture**, **Close resources**, then **Finish saved
   files**. These are separate source/resource/storage steps; they do not prove
   actuator stop. Do not reconnect merely to inspect a saved file.
3. Select **Open saved recording**. This only reads that attempt's owned
   `capture.csrs`; it cannot open a port, finalize files or grant control.
4. Navigate **Previous saved page** / **Next saved page**. Each replaces at most
   128 original records. A received chart marker selects its raw CAN row; rows
   can also be selected directly or with Enter/Space. Non-CAN records remain
   visible by kind and original host timestamp.

The chart is historical, page-local and segment-relative. It uses the strict
motor-target-v1 fixture decoder, not generic DBC/ARXML or measured shaft feedback.
Curves are never joined across page loads. Source labels and structural recovery
describe the saved file, not a live ECU. Finalized can coexist with a faulted
source; Incomplete/Damaged files have no invented terminal Stop/fault/retention
summary. A closed failed-setup writer can be inspected as an unfinalized prefix.

Inspection is disabled until the source is joined and its independent traffic
writer is finished or closed. It never silently closes either. The entire contiguous
prefix is scanned off the event thread for each page; memory is bounded, but
this is not indexed or representative-load-tested. Browser preview cannot read
native files. Reopening an older recording after app restart, a file picker,
persistent catalog and replay are separate planned features; the CLI inspection
above remains available for explicitly selected stable legacy files. New native
recordings use a linked directory; use the growing CLI inspection shown in the
[demo guide](demo-getting-started.md), or the same owned native inspector.

The `--archive` path provides no durability during capture. The incremental
`--record` path acknowledges saved entries on an independent storage worker;
the RX worker never waits for disk/queue space. A full queue latches recording
failure, without inventing CAN loss or automatically stopping capture. Source
Stop/join does not wait for storage; explicit finish/drop can wait for an external
filesystem operation. This remains a low-rate finite tracer, not a high-rate claim.
A writer success reports read-back and file-sync success only, not directory-entry or universal
power-loss protection. Offline integrity checks cannot prove that a previous
writer's sync succeeded. It retains at most 8192 records, bounds each entry to
4096 bytes, detail strings to 256 bytes and the whole file to 4 MiB. It is not
representative-load-verified recording, a complete guarded command audit, long-duration
capture, public export or arbitrary UI import. The bounded owned-attempt desktop
inspector above is available; legacy v1 recordings remain separate.
One separately authorized [finite hardware run](../../hil/fixtures/session-v2-recording-2026-10-16.md)
has verified receive/store/reopen; it does not establish those broader claims.
See the [archive plan](../plans/session-v2-rx-recording.md) and the
[incremental plan](../plans/session-v2-incremental-recording.md).
