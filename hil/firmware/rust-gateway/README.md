# Experimental Rust gateway — RX and guarded target

Independent experiment, not the default production gateway, servo firmware or
an explanation/fix for incident#86. Rust owns protocol/session/output state;
the existing pure Rust codecs are shared with the host. ESP-IDF C drivers and
FreeRTOS remain underneath the Rust HAL. Safe Rust does not eliminate timing
races, deadlock, starvation or FFI/driver errors.

See the [experiment plan](../../../docs/plans/rust-gateway-experiment.md) for
acceptance, comparison limits and the guarded-TX stage. Nothing in this guide
opens serial, flashes a device or authorizes a physical trial.

## Software tests

From the repository root, normal pinned Rust, no ESP SDK needed:

```sh
cargo test --manifest-path hil/firmware/rust-gateway/Cargo.toml
cargo clippy --manifest-path hil/firmware/rust-gateway/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path hil/firmware/rust-gateway/Cargo.toml -- --check
python3 hil/firmware/rust-gateway/tests/build_tool.py
```

The actual C-produced fixture bytes and real host RX coordinator exercise
Rust firmware output. Near misses cover scope, fragmentation, immutable retry
boundaries, write failure, queue/sequence exhaustion, SDK idle/error mapping,
Classic frame forms and witness timing. This is not HIL or representative load.

## Toolchain and build-only packaging

Tooling is deliberately isolated in ignored`hil/.toolchains/rust-gateway`:
espup0.17.1, Xtensa Rust1.97.0.0, ldproxy0.3.4, esp-idf-hal0.47.0,
esp-idf-sys0.38.1, embuild0.33.5 and the committed Cargo.lock.
The compiler installation uses local CARGO_HOME/RUSTUP_HOME and an explicit
export file; do not change the user's shell profile/default toolchain.
[espup](https://github.com/esp-rs/espup#install-subcommand) documents those
installation controls. SDK revision is pinned to ESP-IDF5.5.5 at
`b774170ff46c393eeb5e495ea37936038d3f4f4f`, not silently upgraded by Cargo.

`tools/build-image.py` requires that existing SDK and compiler root explicitly.
It changes into this package before Cargo so its target configuration is
actually used. Default packaging refuses a dirty checkout, wrong SDK/compiler,
unexpected generated console/watchdog/clock configuration, different image
offsets and a mismatched ELF profile. It uses Cargo's actual producer artifacts
and converts the **final Rust ELF**, not the SDK's link-helper`libespidf.bin`.
The bundle binds relevant source hashes, revision, lockfile, actual SDK/config,
ELF and all three image hashes. No flasher is provided.
The SDK's offline partition-size check runs on the final Rust app, not only
the SDK link-helper application.

```sh
mkdir -p hil/artifacts
python3.12 hil/firmware/rust-gateway/tools/build-image.py \
  --profile safe \
  --sdk /absolute/path/to/esp-idf-v5.5.5 \
  --compiler-root /absolute/path/to/this/worktree/hil/.toolchains/rust-gateway \
  --output /absolute/path/to/new-safe-bundle
```

Safe builds start no gateway peripherals. Replacing`safe` with the explicit
`physical-rx` profile compiles the RX experiment, but still does not flash/open.
The separately named`physical-guarded` profile includes the fixed guarded TX
path. RX and guarded Cargo features are mutually exclusive. Packaging checks
that TWAI transmit is linked exactly in guarded images, never safe/RX.
`--development` permits a dirty compile with`source_bound=false`; such output
is not an approved deployment image. Create-new output is never overwritten.
A failed build leaves its log/prefix, not a successful manifest. Manifest
creation is a build receipt, not hardware authorization or reproducible-build
certification. Recheck image/source identity before any approved deployment.

## Platform behavior and comparison differences

Physical RX: UART0 GPIO1/3 at115200/8N1, RX ring1024, TX ring/event queue0.
Classic CAN GPIO21/22 at500000 in normal mode: controller ACK is possible,
but no application CAN TX path exists. GPIO26 starts LOW; one edge at most
after a completed loop when100ms has elapsed. No independent timer/ISR,
watchdog feeding, catch-up edges or automatic restart. No servo/PWM/ECU change.
Wiring is historical intent until freshly confirmed by the operator.

Four ordinary output slots plus one reserved transition retain old evidence
ahead of Ready/Stopped. Full local UART write activates/completes a boundary,
not peer receipt. Partial write/overflow/source failure is permanent for that
instance. CAN bursts above the small queue can intentionally fail; no claim
of high-rate capture or losslessness. Inactive capture discards unadmitted CAN
observations; that is not retroactive coverage.

Rust task stack is16384 bytes versus the saved C baseline's3584. RX sequencing,
HAL wrappers and explicit1-tick yielding also differ from the guarded C image.
Generated160MHz CPU,1000Hz RTOS, boot watchdog9000ms, interrupt watchdog300ms
and task watchdog5s/idle checks match the saved C configuration; no watchdog
change is used to make this experiment pass. Record these confounders.

The debugger-visible symbols`CANSIM_RUST_GATEWAY_STAGE`,
`CANSIM_RUST_GATEWAY_ERROR`,`CANSIM_RUST_GATEWAY_ALERTS` and
`CANSIM_RUST_WITNESS_ERROR` retain phase/SDK/runtime error information.
Stages:1 entry,2 UART init,3 CAN init,10 UART pass,20 alerts,30 CAN receive,
40 UART write,50 step completed,60 yield,70 dispatch. RX source errors park
without dropping live drivers; guarded faults retain drivers and serve only
the passive diagnostic loop. A stopped witness can mean deliberate fault
handling, broken instrumentation, task stall or reset—not necessarily a watchdog.
Initialization failures may drop partially created drivers; the same retained
error symbol distinguishes that path. GPIO failure disables only the witness.

## Guarded profile

### Explicit R6 diagnostic variant

The opt-in R6 experiment adds `--raw-substages` alongside the build tool's
explicit `--breadcrumbs --profile physical-guarded`. Its schema3 query uses
`fault-diagnostics ... --raw-restart`; `same-open-diagnostics` uses explicit
`--rust-r6`. Schema3 exposes per-core raw ROM reset codes sampled at boot;
255 means unavailable/out-of-byte-range. CPU1 can reflect a different core
reset lifecycle, and neither value proves immediate predecessor provenance.
The breadcrumb's UART stages are 11 (immediate SDK read) and 12 (timed SDK
read). R6 returns these as legacy stage10 to a schema2 client. R5 firmware
may reject saved R6-only stages after rollback; do not rely on such a downgrade
to preserve evidence. The R6 GPIO33 marker drops between the two calls, unlike
R5's one outer interval. These extra markers and RTC writes can perturb timing.

For the separate RTC-overhead comparison, `--failure-only` is accepted only
with the guarded `--breadcrumbs --raw-substages --panic-uart` build. It skips
routine RTC progress publications, but still publishes boot and handled failure
entries and retains the external markers. A watchdog without a handled failure
may leave the boot entry as the newest record: it is not the last executed
stage. Select `r6-panic-failure-only` in the campaign; manifest mismatch is an
error, not an implicit fallback. Building does not authorize a physical run.

For a separate GPIO33-overhead comparison, `--no-driver-marker` requires the
guarded panic-UART raw-substage profile with full RTC progress (not
`--failure-only`). GPIO33 remains configured but its driver-entry/return
toggles are removed; it no longer witnesses driver-call intervals. Select
`r6-panic-no-driver-marker` for an explicitly authorized campaign. D4 high
sample counts are descriptive, not a GPIO32 failure or a health assertion.

Schema3 is separate and never silently falls back. The R6 build, JSON and
campaign support are diagnostic instrumentation, not a demonstrated fix,
watchdog proof, GPIO timing guarantee, or permission to flash/query. A healthy
campaign session does not itself query or prove schema3 support; a separate
approved read-only query and marker pilot are required before the campaign.
Native desktop/MCP schema3 presentation is deferred; no new authority is added.

### Optional R4 first-fault diagnostics

The [bounded diagnostic contract](../../../docs/architecture/gateway-first-fault-v2.md)
adds one read-only query to this experimental guarded image. It freezes first
reason/stage, handler software time or unavailable, internal/SDK code, exact
consumed alert bitmap and separately qualified post-detection CAN status.
Later faults cannot overwrite the first. Queries do not clear faults, Start,
Arm, drain frozen evidence or retire Unknown. Uncertain writes close all output
permanently. Default C/native behavior and MCP paths are unchanged. The optional
native startup attachment below is selected separately. One explicit
R4 flash and healthy/no-retained-fault query now have hardware evidence in the
[R4 deployment receipt](../../../docs/plans/rust-gateway-experiment.md#r4-authorized-deployment-and-one-query--2026-10-27).
Later healthy receive/neutral command-path checks are recorded in that plan.
Fault-path retrieval and incident closure remain unproven.

Offline decoder (no serial opening), from the repository root:

```sh
cargo run --manifest-path hil/firmware/rust-gateway/Cargo.toml \
  --example fault-diagnostics -- \
  --decode /absolute/path/serial.diag --id 77 --out /absolute/path/NEW-report.json
```

The actual query request ID is saved in query-result.json. Do not use77 unless
that is the original request ID. JSON is historical, source-linked to the
separate raw diagnostic file, with decimal-string u64 identities/times.

The tool also prepares an explicit hardware mode, **not authorization to run**:

```sh
cargo run --manifest-path hil/firmware/rust-gateway/Cargo.toml \
  --example fault-diagnostics -- \
  --query /dev/cu.EXACT-GATEWAY --isolated-bench --servo-power-off \
  --out /absolute/path/NEW-query-directory
```

Before any such run, obtain fresh permission/role/ownership/topology confirmation
and verify servo supply OFF. Opening serial may affect reset lines. The tool
opens one selected endpoint, sends one diagnostic query (never capture/control),
reads for at most2seconds/256 calls with50ms read timeout, releases the port,
then saves serial.diag, query-result.json and first-fault.json. OS open/write/
flush duration is not proved bounded. No retry/reset/flash/Arm/CAN command.
The directory/files are create-new; failed setup/query can leave empty or
incomplete files, which are never a successful report. Old images do not answer;
a missing reply is an error, not proof of health. Initialization and terminal
clock park cannot be retrieved through this path; a debugger may still be needed.

### Same-open receive diagnostics (experimental host)

This separate harness keeps one port/reservation from opening through capture
and failure-query. It never exposes Arm or target control. With fresh explicit
bench permission and external servo supply OFF only:

```sh
cargo run --offline --manifest-path hil/firmware/rust-gateway/Cargo.toml \
  --example same-open-diagnostics -- \
  --port /dev/cu.EXACT-GATEWAY --rust-r4 --isolated-bench --servo-power-off \
  --seconds 2 --out /absolute/path/NEW-observation-directory
```

Exactly one Discover/Start/Stop per needed operation, no protocol retry. Capture
lasts1..10 seconds after Ready; normal reply deadlines remain unchanged. The
overall budget is seconds+6 and20000 polls, plus at most one2s/256read/8192byte
fault query on failure. Reads use50ms timeout; OS open/write/flush and disk work
are not hard-deadline guarantees. An uncertain write or unusable reader inhibits
querying; old partial-frame tail cannot establish a diagnostic reply. No cleanup
Stop/reset/re-open/retry follows failure. Healthy Stop needs no query.

Output directory is create-new. After port release: `serial.diag` (4096events/
64KiB/30s bounded prefix with explicit truncation), `capture.rxv2` (unchanged
original source receipt) and `observation.json` (original failure versus query
outcome/export errors, report u64 values as decimal strings). Failed sources
remain failed even when report retrieval/export succeeds; required export
failure also makes overall `ok=false`. Empty/incomplete artifacts can remain
after setup/export failure. No crash durability or complete bus capture claim.
No app/desktop/MCP path launches this harness automatically; default C lacks the query.
Do not flash again merely to run this harness on the already installed R4.
The command above is preparation, not physical-run authority or a reproducer.
One separately authorized healthy receive/Stop/save/reopen trial now passes;
the [R4b receipt](../../../docs/plans/rust-gateway-experiment.md#r4b-healthy-physical-path-acceptance)
does not establish on-device failure-query retrieval or the historical cause.

### Native startup diagnostics (opt-in)

The experimental desktop can collect the same historical report during its
original discovery/Start failure, before releasing that connection. From this
worktree's `apps/cansim-desktop`, with the reference frontend runtime installed:

```sh
CANSIM_RUST_FIRST_FAULT=1 npm run tauri -- dev
```

This selects the explicit Rust extension; it does not open hardware. Connect still
requires a separately authorized isolated-bench action. Keep normal bounded
serial diagnostics enabled. Unset the variable or use0 for default behavior;
use1 for R4 or2 for the R5 diagnostic image. Other values are refused before opening. Default C peers are unsupported;
firmware support is never inferred from the endpoint name or USB descriptor.

On discovery/Start failure or an observed non-panic runtime source failure,
one query runs on the same owned port with a2s/
256-read/8192-byte budget and50ms reads; uncertain original I/O inhibits it.
No query retry, second opening, cleanup Stop or recovery follows failure.
Original source failure and blocked controls remain unchanged. Healthy Stop,
ordinary close, Drop and panic cleanup do not query. Silence by itself is not
necessarily a source failure. OS open/write/flush bounds are not guaranteed by
the read budget.

For R5 reset breadcrumbs, build the explicitly guarded diagnostic image with
the build tool's `--breadcrumbs` flag and select `CANSIM_RUST_FIRST_FAULT=2`.
R4 remains `1`; no version fallback is attempted. Explicit `--restart` on the
`fault-diagnostics` query or offline decoder selects schema2. The report includes
the current reset reason and last valid committed instrumented boot's stage,
phase and software time, if the reset type and journal checks permit it.
GPIO32 marks deliberate failure and GPIO33 brackets selected driver calls;
these pins and probe wiring must be verified before a separate physical run.
RTC data is not persistent across power loss; reset survival, marker levels
and diagnostic overhead are unverified on hardware. See the
[R5 plan](../../../docs/plans/gateway-r5-diagnostic-breadcrumbs.md) and
[report contract](../../../docs/architecture/gateway-first-fault-v2.md#r5-reset-and-progress-extension).

After source release, Diagnostics shows **Rust first-fault · historical**
and the path to private `first-fault.json` beside serial/connection diagnostics.
Query outcome and export outcome are independent. Identity/time values are
decimal strings; handler time is not wire-event time, CAN status is a qualified
post-detection sample. Neither a missing reply nor a report with no retained
fault proves health. Query bytes
may fall outside the expired original serial prefix. Existing native DTOs expose
the same passive data; physical MCP operations remain unsupported. Offline
composition/monitor regressions pass. One [healthy native run](../../../docs/plans/rust-gateway-experiment.md#r4c-healthy-native-path-acceptance-2026-10-28)
now verifies historical notRequested/exported rendering and source/save/reopen,
not a fault reply or fault-path HIL. Do not flash again solely to enable this
host option on installed R4.

### Existing guarded control

The Rust guarded owner shares the real RX reducer/outbox, not a C runtime shim.
It adds full capture/configuration scope,30-second grants, one pending intent,
one-use dispatch and one outstanding controller ID. Only standard Classic data
`0x100`/DLC3 with enabled target0..1000 exists; there is no arbitrary CAN sender.
Ready grants no permission. Fresh Start/Stop/Disarm cancel pre-controller intent
with old-scope sequenced evidence before the new boundary. Controller-admitted
work blocks replacement and holds Stop pending until a known terminal. Unknown
does not retire it or authorize retry. Disarm never proves actuator stop.

In the R3 repair, Disarm may revoke its exact same-scope **still-retained**
grant even at/after the30s lease. Expiry limits MoveTo admission and final CAN
enqueue, not revocation. A late Disarm retires any pending target as Expired
before its Disarmed reply; it does not renew a lease or clear live/Unknown
controller work. Wrong tokens/stale scope cannot revoke another grant when
the rejection fits available evidence capacity. Capacity exhaustion still
fails the whole source closed; it never drops evidence to keep a grant usable.
If an earlier expiry path already discarded the token, NotArmed remains a
refusal; no tombstone, fabricated acknowledgement or automatic retry is added.
The existing Unknown branch separately retains the exact revoked token in
live controller work and can acknowledge that revocation without retiring it.
The default C image is unchanged. R3 is now deployed and one gateway-only
native Arm/wait-past-expiry/Disarm check passes with no motor target, confirmed
Disarm/Stop and finalized recording reopen. See the [R3 acceptance receipt](../../../docs/plans/rust-gateway-experiment.md#r3-gateway-only-late-disarm-acceptance).
The earlier powered move used the older image; powered repeated cycles on R3
are still unverified. This is not CAN-load, actuator-stop or incident86 proof.

The platform consumes alerts before UART and again before final fresh-time
dispatch. Hardware submission uses single-shot, zero software TX queue slots,
and no retransmission loop. Only controller-success or controller-error is
reported from unambiguous terminal alerts; no ECU/shaft success is invented.
Source fault retains Unknown when capacity permits, freezes ordinary output,
invalidates grants and disables the task witness. The same UART owner can
service only a bounded passive Discover/Failed lane. An uncertain ordinary or
diagnostic write permanently closes output, preserving the first error and
packet. In R4, non-write reducer faults may also serve the passive diagnostic
lane without changing their first cause. Uncertain output remains silent;
no automatic recovery or reset occurs.

Native tests compose the actual Rust peer with the actual audited host and
real audit storage, including byte fragmentation and Unknown refusal. External
UART/CAN/time are scripted; this is not wire or motor proof. Physical validation
must use the existing explicit session-v2 guarded host/audit path, not a raw
serial sender or legacy protocol. RX-only host tooling remains no-TX.

Before any hardware action follow the [HIL safety contract](../../../docs/safety/physical-bus-and-automation.md)
and fresh role/port/wiring/actuator/probe/ownership preflight. Do not use a
guarded host with the RX-only image, or infer guarded capability from an RX
handshake. The explicit guarded image/host selection and mandatory audit are
required before the fixed command. Physical acceptance belongs in the plan;
build receipts never authorize a flash or command.
