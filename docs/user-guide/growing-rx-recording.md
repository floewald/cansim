# Growing RX recording — software demo

This exercises the real RX application owner, bounded recording worker, linked
files and disk reader without opening hardware. Startup uses the existing C
fixture; subsequent CAN observations are explicitly synthetic and codec-produced.
The peer is paced to storage: this verifies correctness, not throughput or soak.
This command does not open a physical source. The existing guarded native workflow
now has its own [Settings-bound growing recorder](recording-storage.md).

From the repository root, choose a **new** output directory:

```sh
cargo run --locked -p cansim-application --example growing-rx-recording --offline -- \
  demo /tmp/my-growing-rx-run 4500 32768 10000000 next
```

Arguments after `demo`: new directory, synthetic CAN frame count, maximum trace
bytes, total run budget bytes, and `next` or `stop` at the trace limit. Existing
paths are refused. The fixed demo run ID is a synthetic fixture label, not device
identity. No production byte defaults are selected here.

4500 frames produce more than9000 journal records: raw reads and decoded
observations are separate facts. Only two display records are retained. After
deliberate capture Stop and source close, recording finish drains its bounded
queue and publishes the matching terminal receipt. Output shows submitted versus
acknowledged counts and the independently reopened result.

Inspect a bounded page later:

```sh
cargo run --locked -p cansim-application --example growing-rx-recording --offline -- \
  inspect /tmp/my-growing-rx-run 8200 16
```

Offsets are journal-record numbers, not CAN-frame numbers. Reopen scans the whole
verified prefix sequentially but retains only the selected1..256 records.
An index remains later work; the native owned-recording inspector supports bounded pages.

## Limits and failure meanings

Byte accounting includes headers, links, entries and reserved terminal space.
V2 keeps512 bytes available in a trace/run for its terminal receipt; earlier
closed traces may leave spare room. Charged bytes include the consumed initial
pending marker, so they can exceed the directory's final byte sum. No silent
deletion or overwrite is performed. Native Settings bind the corresponding
policy to future guarded-v2 traffic recordings; this CLI keeps explicit byte arguments.

At a configured limit, recording stops with a typed reason and remains an
incomplete prefix; RX can still reach its requested frame count and clean Stop.
Storage failure/queue overflow also stops optional recording without claiming
CAN loss or source Stop. A finalized recording can contain a **Failed** source
summary: successful file publication is not successful capture or actuator stop.
Drop, source panic, uncertain terminal writes or interrupted publication cannot
publish a finalized run. CRCs detect accidental damage, not hostile tampering;
file sync checks are not universal power-loss guarantees.

No physical run, firmware change, native-window acceptance, representative-rate
result or real-duration soak is claimed by this software demo.
