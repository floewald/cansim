# Synthetic gateway startup producer vectors v1

`gateway-startup-producer-v1.hex` is generated through the actual portable C
packet parser, gateway session, runtime, evidence queue, response writer and
COBS/CRC encoder. It is not a hand-written host mock, original hardware trace,
repair, complete authority audit or public file format. All data is Cansim-owned
synthetic input. Schema/header version identifies this small fixture layout,
not a new gateway wire protocol; packets still use existing wire v1.

| Rows | Scenario and wire meaning |
| --- | --- |
| `cold.0..1` | First capability at sequence 0, then admitted observation 1. Pre-activation observations are not emitted. |
| `warm.0` | Prior capability 0 establishes the old host. Exclude this row for the fresh-host case only. |
| `warm.1..3` | Older observation 1, refreshed capability 2, later observation 3. Actual writer drains only the older prefix before the reply. |
| `recovery.0` | Prior capability 0. An admitted observation 1 is then unavailable after the simulated transport-write failure. |
| `recovery.1..3` | New capability 2, unknown loss 3, observation 4. Recovery must not silently claim clean continuity. |

Boot/configuration are synthetic 7/11, host-selected adapter/channel are 1/0,
capability request is 99 and nominal bitrate is 500000. Frames are standard
Classic `0x101` motor-fixture status, with fixed injected device timestamps.
The generator performs no USB/UART/CAN access and enables no H2 control.

## Reproduce and check

From the repository root:

```sh
cmake -S hil/firmware/h1-portable-cores -B target/cansim/startup-composition-host
cmake --build target/cansim/startup-composition-host --target h1_gateway_startup_vectors h1_portable_cores_tests
ctest --test-dir target/cansim/startup-composition-host -R '^h1_(gateway_startup_vectors_consistency|portable_cores_tests)$' --output-on-failure
cargo test --locked -p cansim-application --test gateway_startup_composition_contract
```

To deliberately regenerate after a reviewed producer change:

```sh
target/cansim/startup-composition-host/h1_gateway_startup_vectors > hil/fixtures/gateway-startup-producer-v1.hex
```

Inspect the byte/meaning diff and rerun both sides; do not simply bless new
bytes to make tests pass. The C consistency test fails when committed output
is stale. The ordinary Rust gate consumes the checked-in fixture without
requiring a C compiler. The existing `h1ctl host-test` also includes the C
consistency check. Generator checks remain active under Release/NDEBUG.

The Rust contracts test 1/7/256-byte read chunks, cold/fresh/established hosts,
application fault latching and retained recovery loss. A deliberately reordered
copy proves that putting capability ahead of old evidence yields a sequence
fault; it does not change the generated original. These tests intentionally
**reproduce the current lifecycle mismatch** and protect existing guards. They
are not tests of a repaired Start/Stop protocol. See the
[repair checkpoint and open lifecycle decisions](../../docs/plans/gateway-host-startup-composition.md).
