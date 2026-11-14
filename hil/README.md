# Hardware-in-the-loop bench

This directory is the self-contained home for Cansim's physical learning and
HIL bench. It intentionally stays separate from the simulator and desktop
product code: normal development must never require the hardware.

## Layout

```text
hil/
├── docs/       bench plan, wiring/inventory, vendor reference index
├── firmware/   ESP32 gateway, motor-ECU firmware and guarded tooling
├── host/       opt-in host-side HIL checks and protocol tests
└── fixtures/   safe test scenarios and expected causal event sequences
```

Choose the procedure for the claim being checked; do not run every profile.

| Task | Read next |
| --- | --- |
| Prepare the isolated C5 FD or LIN capture | [First C5 FD and LIN session](docs/c5-fd-lin-preparation.md), with build-only roles and pending physical checks. |
| Identify parts or plan wiring | [Hardware inventory](docs/hardware-inventory.md), then [bench plan](docs/bench-plan.md). |
| Build/flash a selected gateway or ECU role | [Firmware/tooling guide](firmware/README.md), then the selected role's guide. |
| Verify the initial independent wiring tracer | [H0 ping/pong guide](docs/bringup-pingpong.md). This is not the Cansim gateway protocol. |
| Receive or control through the current Cansim demo | [Demo getting started](../docs/user-guide/demo-getting-started.md), selected H1/H2 profile. |
| Verify the new background H2 path before UI/recording integration | [Early duplex verification](docs/h2-duplex-verification.md): receive first, then separately authorized guarded control. |
| Prepare the explicit v2 receive-session tracer | [Session-v2 RX CLI](docs/session-v2-rx-cli.md): actual-C fixture demo and opt-in gateway-only profile; legacy UI stays v1. |
| Prepare the explicit v2 guarded gateway image | [Guarded v2 profile](docs/session-v2-guarded-profile.md): separate build/manifest and single-shot controller seam; native/HIL control remain pending. |
| Prepare the separate Rust gateway experiment | [Rust gateway guide](firmware/rust-gateway/README.md): standalone RX/explicit guarded profiles and build-only bundles; acceptance is tracked separately. |
| Prepare one headless guarded-v2 cycle | [Guarded v2 CLI](docs/session-v2-guarded-cli.md): synthetic transport/owner/audit/trace proof and explicit opt-in HIL procedure; no native or physical proof implied. |
| Verify the bounded fault profiles | [Fault-bench procedure](docs/fault-bench-verification.md). |
| Prepare the v2 Failed-discovery exercise | [Controlled Source-fault procedure](docs/session-v2-source-fault.md): software-injected startup failure, not an electrical fault generator. |
| Observe gateway startup and first UART progress | [GPIO25 stage-marker preparation](docs/gateway-gpio25-stage-marker.md): separate fault image, complete framed pulses, no normal-image GPIO output. |
| Locate runtime progress around a watchdog reset | [Runtime progress preparation](docs/gateway-runtime-progress.md): separate normal guarded diagnostic image, not Source-fault injection or a watchdog fix. |
| Prepare the logic analyser and observe gateway UART startup | [Beginner analyser guide](docs/logic-analyser-getting-started.md), then the [paired measurement](docs/startup-uart-measurement.md). Tool preparation does not authorize discovery/capture. |
| Add a powered servo or debugger | [Actuator preflight](docs/servo-actuator-preflight.md), including independent power-off. |

Check the [current-work pointer](../docs/plans/current-work.md) for completed
checkpoints, not live permission. Vendor PDFs and their source/version manifest
are in [docs/vendor](docs/vendor/README.md).

All physical attempts require current preflight under the
[safety contract](../docs/safety/physical-bus-and-automation.md). Historical run
records establish only their stated evidence, not readiness for a new action.

## Scope

The separate Classic CAN and ESP32-C5 CAN FD learning benches have different
firmware/protocol profiles. The [C5 reference](firmware/c5-fd-reference/bench/README.md)
has one measured FD request/reply; product C5 capture/recording integration
and sustained physical validation remain pending. Do not mix the networks or
infer product support from that reference exchange.

Do not connect this non-isolated learning bench to a vehicle or company bus.
