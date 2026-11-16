# Recording load probe — no hardware

This optional engineering tool exercises real RX intake, the bounded recorder,
linked files and verified page reads. C-produced startup is followed by
explicitly synthetic codec-produced CAN observations. It cannot open a physical
port or send a motor command. It is not the virtual-network product simulator.

Build once, then use a **new** directory for each case:

```sh
cargo build --locked -p cansim-application --example recording-load --release --offline
target/release/examples/recording-load /tmp/cansim-load-single 1000 1 256 0 10
target/release/examples/recording-load /tmp/cansim-load-burst 1000 8 256 0 80
target/release/examples/recording-load /tmp/cansim-load-slow 300 32 8 25 0
```

Arguments are directory, frame count, maximum frames per burst, recorder queue
capacity, artificial delay per append (ms), and minimum burst-generation
interval (ms). Bounds:1..20000 frames,1..32 frames/burst,8..256 queue slots,
0..100ms append delay and0..1000ms burst interval. Zero interval means no arrival
pacing; otherwise host scheduling may make arrivals slower, with no catch-up
backlog. Arrival never waits for disk progress. The first two examples request
about100 synthetic frames/s at most; they are not timing acceptance thresholds.

The explicit probe byte policy is32KiB linked traces and64MiB total. It does
not read/change desktop Settings. A120-second receive guard closes an incomplete
run rather than waiting indefinitely; it is not a soak duration or guaranteed
OS I/O deadline. Source closes before storage joins. Existing paths refuse
without overwriting. Files remain available after failed runs.

## Read the result

- **Source:** actual accepted frames, Stop/fault and source omissions. Synthetic
  device times are separate from measured host elapsed time.
- **Recording:** submitted versus acknowledged records, closure, first failure
  and size-limit reason. Queue overflow does not mean source/CAN loss.
- **Sampled maxima:** observed display count and submitted-minus-acknowledged
  backlog, not exact peaks, allocator use or RSS. Display capacity is2.
- **Reopen:** independently verified contiguous prefix and actual source summary
  if finalized. Successful source Stop alone cannot certify a saved trace.
- **Full-prefix scans:** first/middle/tail page positions each reverify the whole
  recording. At most128 selected records are retained. These are not index seeks.

Exit0 means source frame/Stop/omission checks and saved/reopened counts/summary
agree. Exit1 can be expected for the slow-writer example: read the independently
reported healthy source and incomplete saved prefix. No storage retry, automatic
deletion or hidden healthy-tail recovery occurs. Compare release-build results
only with their host/build/workload context; no machine-dependent speed threshold
is added to CI. Actual elapsed-time HIL soak, physical CAN/UART load, native
rendering and broader protocol/payload workloads remain separate acceptance.

For the storage-paced correctness demo, see
[growing RX recording](growing-rx-recording.md). Execution evidence and the next
decision are in the [load checkpoint](../plans/recording-load-probe.md).


## Configured Classic/FD snapshot measurements

A separate `configured-recording-load` example measures configured virtual runs
and their stopped `.cscr` snapshots. It is not the RX queue/segmented-recording
probe above. Build once and use fresh absolute destinations:

```sh
cargo build --locked --release -p cansim-workspace-local --example configured-recording-load
target/release/examples/configured-recording-load /tmp/cansim-configured-classic-256 classic8 256
target/release/examples/configured-recording-load /tmp/cansim-configured-fd-1024 fd64 1024
```

Use a new absolute output directory for every case, select
`classic8` or `fd64`, and request 0..1024 frames. At the maximum, the probe
explicitly requests one additional emission and checks the source limit; it
still stops/releases the owner and saves the retained original prefix.

The JSON receipt distinguishes host elapsed time from deterministic virtual
time, records the actual archive size and checks all rows after reopening with
a new owner. First/middle/tail historical query timings describe this bounded
snapshot implementation, not indexed access or continuous recording throughput.
Output is suitable for terminal automation; it does not change MCP permissions,
Settings, hardware, the 1024-frame bound or storage durability. Failed runs keep
artifacts and return nonzero. Compare optimized builds on an idle host; do not
turn one measurement into a cross-machine timing guarantee.
