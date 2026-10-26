# Experimental Rust gateway — RX only

Independent experiment, not the production guarded gateway, servo firmware or
an explanation/fix for incident#86. Rust owns protocol/session/output state;
the existing pure Rust codecs are shared with the host. ESP-IDF C drivers and
FreeRTOS remain underneath the Rust HAL. Safe Rust does not eliminate timing
races, deadlock, starvation or FFI/driver errors.

See the [experiment plan](../../../docs/plans/rust-gateway-experiment.md) for
acceptance, comparison limits and the later guarded-TX stage. Nothing here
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
40 UART write,50 step completed,60 yield. Source errors park without dropping
live drivers or retrying. A stopped witness can mean that deliberate error
park, broken instrumentation, task stall or reset—not necessarily a watchdog.
Initialization failures may drop partially created drivers; the same retained
error symbol distinguishes that path. GPIO failure disables only the witness.

Before any hardware action follow the [HIL safety contract](../../../docs/safety/physical-bus-and-automation.md)
and fresh role/port/wiring/actuator/probe/ownership preflight. Do not use the
guarded Operate panel with this RX-only image. Later sending must preserve the
existing full-scope grants, expiry, one-use target, audit and controller-Unknown
guards, not expose an unrestricted CAN writer.
