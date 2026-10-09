# H1.3 fixed Motor Bench UI tracer

**Status:** Implemented fast-lane UI tracer on branch `codex/h1-3-motor-bench-ui`.

## Outcome

Extend the existing Tauri workbench with one read-only **Motor Bench (fake
physical)** view. It opens a host-injected private H1.2b snapshot and renders
its explicit `FakeGatewayTest` source, adapter/channel/bitrate profile, raw
physical facts, loss/discontinuity evidence, and linked target-versus-actual
motor samples.

## Non-goals

- No serial port, ESP32, hardware discovery, live ingress, replay, repair,
  external file picker, or physical HIL claim.
- No arm/disarm, lease, Apply, Stop, or arbitrary CAN-frame send control.
- No generic panel framework, imported ARXML/DBC interpretation, or claim that
  a finalized snapshot proves complete electrical-bus capture.

## Acceptance evidence

| Acceptance claim | Evidence | Near miss | Still unproven |
| --- | --- | --- | --- |
| The panel identifies its source as fake, never physical/HIL. | Backend DTO test and frontend build. | A source token outside the fixed development fixture is rejected. | Live adapter source selection. |
| Raw facts, recording disposition, retention exhaustion, and motor samples remain visible together. | DTO test with statuses and a typed loss fact. | Loss clears current continuity; a chart cannot bridge it. | Long-running live capture. |
| Chart selection links back to a raw fact sequence. | DTO carries each sample's immutable raw sequence; frontend build consumes it. | A missing raw fact cannot be selected. | Native-window interaction on each target OS. |
| No physical action enters the desktop command surface. | Tauri command-surface test and source inspection. | No command accepts frame, port, adapter, or arm arguments. | H1.4 guarded physical control. |

## Checkpoint plan

1. Add a fixed fake physical snapshot fixture/DTO in the application layer,
   with a focused contract test. It owns the data and keeps adapter I/O absent.
2. Add the narrow Tauri command and its DTO test; it takes no argument and
   cannot select an adapter or source.
3. Render the read-only workbench mode and run the focused desktop test plus
   `npm run build`. Complete the fast lane with `cargo xtask check` only if
   Rust contracts or documentation changed.

## Evidence completed

- `cargo test -p cansim-application --test physical_motor_bench_contract`
  proves the fake fixture is saved/reopened, preserves the explicit loss fact,
  and breaks the target/actual series into distinct segments.
- `cargo test -p cansim-desktop` proves the desktop DTO retains the fake label,
  loss row, bitrate, and raw-event chart link.
- `npm run build` in `apps/cansim-desktop` compiles the React/Tauri client.
- `cargo xtask check` passes for the Rust and Markdown workspace.

## Intentional non-claims and handoff

The desktop creates a new temporary **fake** snapshot on entering this view so
it can exercise the H1.2b save/reopen path. It has no physical adapter, serial
port, live update, external artifact access, arm state, lease, Apply, Stop, or
transmit capability. H1.4 is the next implementation boundary: the versioned
serial/device bridge and its guarded physical-session command path.
