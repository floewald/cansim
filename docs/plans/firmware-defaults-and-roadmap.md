# Firmware defaults packaging and next-work alignment

Base synchronized main `906f179`; branch `codex/firmware-defaults-and-roadmap`.
Bounded outcome: ship the baseline SDK inputs missing from a clean checkout,
protect that boundary with a regression, and align the existing roadmap after
the two successful RX-v2 HIL attempts. No firmware behavior, recording schema,
UI controls, serial opening, flashing or hardware action in this slice.

## Acceptance / fast lane

1. H0, gateway and motor-ECU `sdkconfig.defaults` are shipped and not ignored.
   Preserve the existing ESP32 target and FreeRTOS 1000-Hz settings exactly.
2. Generated SDK files/builds and local board/port settings remain ignored;
   an exact exception must not expose broader `sdkconfig*` files or authority.
3. The existing firmware static contract invokes the new shipping check.
   Confirm the actual index export contains the baseline files, not only an
   already-populated developer checkout. No SDK/hardware required by this test.
4. Existing recording tests are identified and checked without conflating v1
   artifacts, diagnostic serial logs and future canonical v2 recordings.
5. Backlog/roadmap separate physical adapter setup, logical bench setup and
   operation; current examples remain available for offline tests, not hardcoded
   as the eventual normal workspace. Existing milestone IDs remain anchors.

TDD: `sdk-defaults-contract.sh` fails first because the H0 baseline is ignored.
Focused gate: new shipping contract + existing firmware static guards + selected
recording regression suites + Markdown/link and whitespace checks. This is an
input-packaging/docs change, not another runtime deep lane or full SDK/Rust
workspace rebuild. No new protocol/recording/authority semantics are introduced.
Preserve unrelated backlog/bench/inventory edits, including selective staging
of only this slice's new backlog header if it is updated.

## Recording tests and the next implementation boundary

Existing private v1 recording tests cover typed append/reopen, retained prefix,
missing/truncated/corrupt/out-of-order chunks, pending markers, writer/finalize
failure, source mismatch and bounded inspection. Application tests also use
small approved ESP-derived fixtures to preserve startup faults, unchanged
position samples and damaged-copy recovery. Background-owner tests cover
UI-independent intake, Stop/close ordering and first-failure ownership.

The two latest v2 HIL outputs are bounded **diagnostic** original-I/O captures,
not canonical recordings. Do not feed their bytes into `physical-stream-v1` as
fake CAN facts. The next V2.4 tracer needs a versioned typed persistence boundary:
Start/Ready/Stop/Stopped, identity/configuration/sequence and clock provenance,
bootstrap and rejected/corrupt ingress, explicit omissions and failure receipts.
Preserve legacy readers and reject unsupported schemas. Tests must cover real
C-produced bytes → owner → persist → reopen, plus incomplete/corrupt tails and
a matching diagnostic omission/fault case. A clean writer does not prove a
clean source; a recorded Ready grants no live authority. No real trace payload
is promoted into Git by this packaging slice.

## Verified checkpoint

- Shipping regression fails first on the ignored H0 baseline, then passes after
  exact exceptions and staging the three existing baseline files. Generated SDK
  names, a similarly named local-default file, build paths and operator board/
  port files remain ignored. Existing firmware static guards also pass.
- `git checkout-index` export contains all three baseline inputs. Gateway/ECU
  baseline SHA-256 remains the HIL-tested
  `1ac64f587ebfc0ac672551c8dde4b2682a8c241633d5b7a941cabaa71347e99a`.
  Local check export: `/tmp/cansim-sdk-defaults-export.sBNEuq/`.
- 25 focused recording tests pass: 14 storage, seven background-owner and four
  ESP-derived cases. Exact commands below; local log
  `/tmp/cansim-packaging-recording-tests.log`.
- Markdown/link and whitespace checks pass. No full unchanged Rust suite or
  SDK rebuild/flash was repeated for this packaging/docs boundary. This proves
  shipped baseline inputs, not a universal hermetic build or new runtime HIL.

```sh
bash hil/firmware/tests/sdk-defaults-contract.sh
bash hil/firmware/tests/h1-firmware-static-contract.sh
cargo test --locked -p cansim-recording-local --test physical_stream_recording --offline
cargo test --locked -p cansim-application --test real_esp_recording_contract --test background_recording_contract --offline
cargo xtask docs
git diff --check
```

Next: integrate this bounded slice, then start the V2.4 recording tracer.
Full v2 storage, functional setup UI, shared native operation and long-running
capture remain open. The [roadmap](mvp-milestone-roadmap.md#current-delivery-order--2026-10-15)
brings generic setup work forward without presenting it as implemented.
Gateway stays on the already-tested RX-v2 image, serial unopened this slice.
