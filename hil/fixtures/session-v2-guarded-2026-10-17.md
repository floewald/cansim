# Guarded-v2 recorded CAN cycle — 2026-10-17

Result: **PASS, one approved attempt**. Gateway-only flash followed by one
audited target-725 cycle and independent offline reopen. This is a metadata
receipt, not a promoted raw fixture or native/servo demo acceptance.

Evidence branch `codex/guarded-v2-hil-receipt` starts from synchronized main
`c5c4d2789b437441d6f0cf83bc104ea6381c6a45`. Scope is this measured result and
the resumption pointer; acceptance is artifact readback plus Markdown/diff
validation. No product behavior changes or additional hardware run.

## Fresh authorization and deployment

The operator confirmed the HIL unchanged, then explicitly approved flashing
only gateway `/dev/cu.usbserial-0001` and one recorded target-725 CAN cycle.
ECU `/dev/cu.usbserial-6` stayed unchanged. The servo was disconnected; isolated
two-ESP/transceiver Classic CAN 500000 bit/s, shared ground and existing two-end
termination were unchanged. Both cu/tty aliases were checked for ownership
immediately before flash and run; no owner was stopped. No analyser acquisition.

Clean source/build: `c5c4d2789b437441d6f0cf83bc104ea6381c6a45`.
The source-bound `session-v2-guarded` gateway manifest and actual image hashes
matched before `h1ctl v2-guarded-flash --role gateway` on the named port.
Flash exited zero, verified all three written images and performed its RTS
reset. Board configuration: gateway role, TWAI TX GPIO21/RX GPIO22.
Pinned ESP-IDF revision: `b774170ff46c393eeb5e495ea37936038d3f4f4f`.

| Build artifact | SHA-256 |
| --- | --- |
| Board configuration | `4eb46c817bb10df19f53258c4f06031750be54f4bdf411e53d2db62980e32cfd` |
| Flash arguments | `bf09e23be7daccdcf8b6792ce6b9e23587f7efa4c638eb6589a3278ca8cc6631` |
| Gateway application | `fddcd1b32992b3f421f0cdfe23b00b1ba8eef469052e14db1464e452ec3e0227` |
| Bootloader | `394a034b104f5f69f53f99920f99c7f78582159e916e1368ab220d040cbf6296` |
| Partition table | `7f00b6c042a89b15b0cac534f82ed988caf29278ff5700b0c511eb1b5bb7c820` |

The gateway remains guarded-v2. Legacy native H2/v1 controls are incompatible;
this run did not migrate the UI or restore another image. The manifest is
historical evidence for this revision, not permission to flash after a merge.

## Cycle and offline evidence

Executed the [guarded CLI procedure](../docs/session-v2-guarded-cli.md) once:
explicit guarded profile/port, `--execute-one-cycle --isolated-bench
--servo-disconnected --target 725 --seconds 10`, separate create-new required
audit and optional full-trace paths. Ten seconds is a maximum cycle deadline,
not a promise to record for ten seconds. The cycle and offline trace inspector
both exited zero. Original local directory:
`hil/artifacts/session-v2-guarded-wDPio3/`.

| Boundary | Observed evidence |
| --- | --- |
| Session | LiveEsp32Gateway, adapter 1/channel 0; boot `7307856836757137377`, configuration 1, capture epoch 1. Ready starts at sequence 0. |
| Explicit control | Arm request 10 → Grant; MoveTo725 request 11 → Accepted, tx_id 1 → ControllerSuccess; Disarm request 12 → matching Disarmed. No retry. |
| Real CAN | 5 standard Classic frames: four `0x101` status and one `0x102` heartbeat; admitted frame/TX sequences 0–8 contiguous. |
| ECU observation | Received status initially actual 0/target 0; after controller success, actual 3/target 725, then actual 13/target 725. These are decoded fixture-reported values. |
| Capture closure | Stop request 100 → clean Stopped, next sequence 9. Stop confirmed, first fault None, omitted records/bytes 0/0. |
| Required audit | 11 submitted and acknowledged entries; finished/closed, no failure. Independent reader: Finalized, SourceClosed, 3 intents + 3 dispatches + 5 gateway-evidence entries. |
| Optional recording | 90 submitted and acknowledged records; finished/closed, no failure. Independent reader: Finalized, 90 records, same 5-frame clean source summary; no pending sidecar. Records are not CAN-frame count. |
| Cross-file readback | Offline application readers verify the same source; all audit dispatch/evidence records occur in the original trace, with valid earlier-intent references. No serial transport constructed. |

Gateway software observation times span 24298288–24598444 µs for the admitted
frames. Host receipt clocks remain separate; these are not hardware wire-edge
timestamps. The last status arrived **after Disarm** and still reported moving:
Disarm revokes gateway permission, not the ECU's previously commanded motion.

## Local artifact hashes

Raw logs/files remain ignored/local. No new corpus-promotion permission was
assumed; in particular the flash log may contain device identifiers.

| Artifact | SHA-256 |
| --- | --- |
| `commands.audit` | `eec965c11862a1b014de1b9e7b72fb2a93f8f0292097fc6b1ce88597352dbdd2` |
| `capture.csrs` | `10a56db4ae869e72e1261b396072757ce6c939cbec5317f3f5cd3f46a4f57c25` |
| `host.log` | `e3348b78c0b0de1bd7bead5912d0e90873ca9b98d661b3d3d68d8c41cba486c2` |
| `flash.log` | `d63221bade18b7f3a64c2369f33f1dc879adc1b5c7290a3f134767c1cef7412c` |
| `inspect.log` | `1b02c41295d86119f4448756a2b899a3c933932116c3c870a3f75806b5f4bdde` |

## Limits and next action

Controller success plus subsequent ECU status shows the narrow bidirectional
CAN path and recorded model response. It does **not** establish a
request-correlated ECU application acknowledgement, arrival at target 725,
measured shaft movement, actuator-stop proof, authenticated identity,
independent analyser agreement, representative load, indefinite storage or
fault/recovery coverage. One successful attempt is not a universal reliability
claim. No unexpected fault was observed; no speculative repair/regression was
added. Existing software fault/fixture tests remain separate evidence.

Serial resources closed; no second attempt, ECU flash or firmware restoration.
Next software slice is explicit application setup/native binding of the existing
guarded owner and passive monitor/chart. UI/panel/rest-bus design remains a
discussion gate; long-running recording and servo movement are separate work.
Any later physical action requires a new preflight and named approval.

This metadata-only slice uses the Markdown/link and diff gate, not repeated
unchanged Rust/frontend/firmware suites.

Validation: `cargo xtask docs` passes (213 Markdown files), `git diff --check`
passes. Focused evidence self-review checked claims against host/flash logs,
offline trace and audit cross-file readback, plus actual artifact hashes. No
new behavior, code-review round or additional physical verification was needed.
