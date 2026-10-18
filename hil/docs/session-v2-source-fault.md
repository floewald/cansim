# Controlled v2 Source-fault diagnostic experiment

Status: this RAM-only profile has software evidence, not its own successful
standalone HIL diagnostic receipt. The separate marker variant has
[positive on-device Failed-report evidence and normal restoration](../fixtures/gpio25-observer-2026-10-18.md).
Do not conflate the two image identities. The normal guarded image has
[healthy evidence](../fixtures/guarded-discovery-repair-2026-10-18.md).
This separate image covers Failed discovery without changing wires or
generating an electrical CAN fault. [Plan](../../docs/plans/guarded-source-fault-profile.md).

The [startup-stage diagnostic checkpoint](../../docs/plans/gateway-startup-stage-diagnostics.md)
adds a source-fault-only local RAM record for initialization errors and UART
progress. It emits no debug text or GPIO signal. Its separate marker variant
provides analyser exposure, not this RAM-only profile. Earlier74a60ab firmware
predates that record; the bench is now restored to normal guarded firmware.
RAM fields are not live readiness or fault recovery.

The separate [GPIO25 stage-marker image](gateway-gpio25-stage-marker.md) prepares
an out-of-band observation path after the operator confirmed a free gateway
pin. Its marker-build/flash commands and manifests are not substitutes for this
RAM-only fault profile. No extra GPIO is driven by this profile.

## Mechanism and build

`session-v2-source-fault` is gateway-only. After successful UART/TWAI startup,
before any UART request, it calls the existing Source-failure handler once.
The runtime stays Failed at epoch0; passive Discover reports Failed through
the existing bounded diagnostic slot. Both H2/v2 controller-enqueue entrypoints
compile to refusal. No Start/Ready/control or host-accessible injection/reset
command. Normal-mode CAN ACK remains possible: this is not electrically passive.

Explicit expected-build/configuration guards reject injection in ordinary
images, missing/mixed settings and wrong roles. Separate defaults, build
directory and source-bound manifest prevent normal/fault image substitution.
Normal defaults disable injection. Complete tests/review/integration before
building from a clean selected revision with pinned SDK/observed gateway config:

```sh
hil/firmware/tools/h1ctl host-test
hil/firmware/tools/h1ctl v2-source-fault-build --role gateway
hil/firmware/tools/h1ctl v2-guarded-build --role gateway
cargo build --locked --offline -p cansim-esp32-serial --example session-v2-rx-bench
```

Both manifests must match the same selected source, SDK, board config and every
image hash. Inspect generated configuration: injection enabled only in the test
image; binary UART console/boot/default logs disabled in both. Build opens no
hardware and grants no flash permission.

## One approved procedure, not per-command consent

Freshly confirm role/ports, isolated500k Classic wiring, shared GND/termination,
all actuator power disconnected and free ownership under the
[safety rules](../../docs/safety/physical-bus-and-automation.md). Obtain one
approval for the whole named procedure: test gateway flash, one bounded fault
check, normal guarded restoration, one healthy receive/store/reopen baseline.
ECU/analyser/wiring stay unchanged. No owner killing, Arm or motor commands.
The earlier healthy-run approval does not cover this image or restoration.

Only after that approval, use fresh output paths and record every exit status:

```sh
capture_dir=$(mktemp -d "$PWD/hil/artifacts/session-v2-source-fault-XXXXXX")
hil/firmware/tools/h1ctl v2-source-fault-flash --role gateway \
  --port /dev/cu.usbserial-0001 --isolated-bench
target/debug/examples/session-v2-rx-bench \
  --port /dev/cu.usbserial-0001 --isolated-bench --servo-disconnected \
  --seconds 1 --diagnostics "$capture_dir/fault.diag" --record "$capture_dir/fault.csrs"
target/debug/examples/session-v2-rx-bench --inspect "$capture_dir/fault.csrs"
```

Port values require fresh confirmation. These commands are not authorization.
Expected receive exit **1** is a pass only with a positively decoded, correlated
DiscoveryReport/Failed at epoch0, matching configuration/bitrate, retained raw
reply and explicit `gateway reports Failed`. Require no Start/Ready/TX, no
fabricated Stop and no omitted/truncated required evidence. Silence, deadline,
framing/driver error or missing artifact is not a pass. Offline inspect must
retain the same failed source/report; finalization never means healthy capture.

Only after exactly that expected result, proceed with the approved restoration:

```sh
hil/firmware/tools/h1ctl v2-guarded-flash --role gateway \
  --port /dev/cu.usbserial-0001 --isolated-bench
target/debug/examples/session-v2-rx-bench \
  --port /dev/cu.usbserial-0001 --isolated-bench --servo-disconnected \
  --seconds 5 --diagnostics "$capture_dir/restored.diag" --record "$capture_dir/restored.csrs"
target/debug/examples/session-v2-rx-bench --inspect "$capture_dir/restored.csrs"
```

Require verified flash hashes, new boot, healthy Idle/Ready, real frames, clean
Stop, successful file finish and independent Finalized reopen with matching
source summary. Unexpected behavior stops the procedure: preserve evidence,
report installed image/restoration uncertainty and obtain direction, not hidden
reset/retry or cleanup. Do not remove pending sidecars. Do not leave the test
image installed for ordinary demos; restoration is not recovery in the old boot.

Record exact source/SDK/config/image/host identities, topology/roles, declared
injection, requests/reports/state, original I/O bounds, Stop/recording results
and final image/ownership. Originals stay local under the
[corpus policy](../../docs/engineering/trace-corpus-policy.md); promote raw fixtures
only with explicit approval. This verifies injected software failure on a real
ESP/UART/host path, not electrical fault generation, real controller alert
detection, historical root cause, native UI/control, load or actuator shutdown.
