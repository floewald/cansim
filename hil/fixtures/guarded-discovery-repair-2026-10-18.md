# Guarded diagnostic repair — healthy deployment/receive acceptance

Result: one approved gateway-only flash and one five-second receive/store run
PASS, followed by independent offline reopen. This is the healthy near miss,
not an on-device source-fault injection or historical root-cause resolution.

## Authorization and source

Operator freshly confirmed unchanged isolated bench: gateway
`/dev/cu.usbserial-0001`, ECU `/dev/cu.usbserial-6`, Classic CAN 500000 bit/s,
shared GND/two-end termination and servo disconnected. Operator then explicitly
approved one gateway-only flash and bounded discovery/receive check with no
Arm/motor commands. Both ports were unowned before flash, before receive and
after closure; no owner was killed. ECU and analyser were not opened/changed.

[PR #79](https://github.com/floewald/cansim/pull/79) merged at
`08e51328cb090324d7da118207825731a75bc9e5`; clean main/origin/main matched.
Its tree equals reviewed head `81db5e2`; code equals tested `5632786` (630 Rust
tests, 22 C checks and targeted review). This receipt branch starts at that
merge and changes documentation only.

Pinned ESP-IDF v5.5.5 revision `b774170ff46c393eeb5e495ea37936038d3f4f4f`;
`session-v2-guarded`, gateway, existing observed GPIO21 TX/GPIO22 RX config.
Build PASS after the initial sandbox psutil/sysctl restriction was resolved by
the required execution permission, with no source workaround. Generated SDK
settings preserve no boot/default logging and no console/UART console.
Manifest verifier checked current source/SDK/config, flash args and all images.

Manifest SHA-256 `270319abe2b59844a93211670b53e23e290c36e1d724c6779ad391f600d6ab54`;
app SHA-256 `cadb7193b99d071f165fde7c22380200cf45f32e2c7758a40c59c12d0cffe907`.
App size `0x2c310` in `0x100000` partition. Build-only details remain local at
`hil/artifacts/guarded-discovery-build-FX7VZa/BUILD.md`.

## Single physical attempt

Exact guarded flash helper consumed that manifest; exit 0 and all three written
image hashes verified, followed by its explicit hard reset. No restore/second
flash. The RX-only host command intentionally exercised the guarded image's
shared v2 Discover/Start/Stop subset. It has no Arm or CAN command API; this
does not silently select or flash an RX-only image or certify image identity
from a capability report alone.

```sh
hil/firmware/tools/h1ctl v2-guarded-flash --role gateway \
  --port /dev/cu.usbserial-0001 --isolated-bench
target/debug/examples/session-v2-rx-bench \
  --port /dev/cu.usbserial-0001 --isolated-bench --servo-disconnected \
  --seconds 5 --diagnostics "$capture_dir/host.diag" \
  --record "$capture_dir/receive.csrs"
target/debug/examples/session-v2-rx-bench --inspect "$capture_dir/receive.csrs"
```

These are historical commands, not permission to repeat. Original outputs stay
local/ignored in `hil/artifacts/guarded-discovery-hil-f9zLzf/`; no new raw physical
fixture was promoted. The older approved silent-peer fixture remains separate.

| Claim | Observed evidence | Limits |
| --- | --- | --- |
| Discovery and capture | Idle Report, boot `16200944329521079638`, configuration 1, epoch 0; exact Ready establishes epoch 1, sequence floor 0 | Not authenticated build identity or peer liveness |
| Real CAN receive | 60 admitted standard Classic frames: 50 `0x101`, 10 `0x102`; no reported fault or omissions | Not whole-bus losslessness, ECU command response or shaft feedback |
| Bounded capture closure | Stop request 100; Stopped next sequence 60, clean; exit 0, state Stopped, Stop confirmed, fault None, omitted records/bytes 0/0 | Not actuator-stop or arbitrary lifecycle acceptance |
| Persistence/reopen | 521 submitted/acknowledged records, finalized true; independent inspect exit 0, LiveEsp32Gateway/Finalized/521 records and same source summary | Finite healthy recording, not indefinite capture or power-loss durability |
| Original I/O | 512 diagnostic events, 5590 bytes, truncation None; only Discover/Start/Stop written | Not analyser wire timing or source-fault visibility |

| Original | SHA-256 |
| --- | --- |
| `flash.log` | `37a6dec9e0bc2c8926eb664efc3fd21433c286555541393fc9c74dadf56134e2` |
| `host.diag` | `e437cdbf593b54a61bc4a25c143857f5163fd6893e567a97150a5dd6e1e8ef61` |
| `receive.csrs` | `0101f89509d328149ca422e2801fbae183a50aada7b16cbc699dcb54b685e81d` |
| `host.log` | `ce3f09cc1809faa9a8f535a197cd38a40a082ad5482ac66213a91f6e2902dcb0` |

## Remaining evidence gate

Software fault visibility is repaired and its image has healthy deployment
acceptance. No Source failure occurred in this run, so the on-device Failed
diagnostic path remains unverified. Flash/reset discarded the previous runtime;
success does not prove what caused the earlier silence. Do not loosen wires,
reset/retry or add fault injection under this completed authorization. A bounded
fault exercise needs its own reviewed procedure and explicit approval. Native
UI/guarded control, sustained load and servo are separate claims. Ports released,
gateway left on the new image, ECU/analyser/servo unchanged.
