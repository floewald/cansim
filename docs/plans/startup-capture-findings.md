# Original-byte startup capture findings

Base: `4ed943232a84efc87ee109d4ae577cfadaf038c9`;
branch: `codex/startup-capture-findings`.
Parent: [bounded diagnostics](bounded-serial-diagnostics.md).

## Outcome and evidence

Record one freshly authorized 30-second receive-only attempt and offline
analysis. Documentation-only: no repair, firmware/control change, original-byte
fixture promotion or repeated hardware run. Originals/full metadata/hashes
stay local/ignored under `target/cansim/`.

Acceptance: distinguish diagnostic capture success from failed clean HIL
acceptance; preserve provenance and competing hypotheses; update the return
point without claiming a repair/new permission. Validate Markdown/diff, not
unchanged Rust/desktop suites.

User confirmed isolated unchanged gateway `0001` / ECU `6`, shared ground,
onboard termination and disconnected/unpowered servo. No owner was reported
before/after; none terminated. Clean source `4ed9432`; only gateway opened;
no Arm/target, flash or intentional reset. Both ports released.

- **Export succeeded:** 1044 I/O records, 21972 retained bytes, no truncation,
  final export marker. Post-close export, not crash durability.
- **Clean acceptance failed, exit 1:** first original read contains two
  separately delimited malformed COBS candidates. Decoder rejects both;
  fault remains latched despite later valid observations.
- **Later captured packets:** one capability plus 359 CAN observations
  (299 standard `0x101` status, 60 standard `0x102` heartbeat). Gateway sequence
  is contiguous from capability; no whole-wire completeness claim.
- **Handshake:** one host-accepted 16-byte capability request and successful
  flush; matching report accepted by wrapper time ~10.8 ms, no retry. Host
  chronology is not device receipt or causal-response proof: fixed ID 1 is
  reused, so an already-pending same-ID report is not excluded.
- **Display:** console printed 356 CAN rows plus capability; refresh leaves
  final tail undisplayed. Full captured counts come from original-byte replay.
  Historical status remains available, current status invalidated by fault.

Artifacts: `target/cansim/h2-startup-2026-10-10-rx-02.diag`, adjacent `.log`,
`.md` run record and `.analysis.log`; scratch reader
`target/cansim/analyse-startup-rx-02.rs`. Original successful read chunks were
fed in order into the actual Rust decoder, asserting rejection/packet counts,
correlation and sequence continuity. A minimized **copy** reproduces both errors
at 1/2/4-byte fragmentation. No original bytes are committed here; local replay
is not yet a permanent regression or a production repair.

## Discriminating analysis

| Hypothesis | Result / remaining uncertainty |
| --- | --- |
| Missing reply / delayed retry in this attempt | Not observed: matching report accepted before retry. Earlier uncaptured incident remains separate. |
| Only one suffix of an intact packet on attachment | Insufficient alone: an intact COBS suffix has no internal delimiter, but two malformed candidates precede a valid envelope. |
| Driver/USB-UART acquisition, lost bytes or gateway egress issue | Open. Wrapper starts after serial open; earlier ingress/open actions and gateway egress are not observed. |
| CAN electrical fault or ECU crash | Not established by serial framing errors. Later real CAN continued; metadata supports boot continuity, not binary attestation. |

The generic shutdown error mentions possible authority/dispatch uncertainty
because close refuses **any** fault, not because a control command was proved
outstanding. Only capability traffic was written. Timeouts are idle I/O facts,
not framing faults. Wrapper/worker/device times have distinct epochs.
Independent fresh-context analysis confirmed these limits; no second experiment.

## Next bounded outcome

1. With approval for a tiny sanitized original-derived fixture, add permanent
   lowest-layer/real-adapter replay assertions plus a valid near miss.
2. Decide startup acquisition/readiness semantics from evidence: preserve
   rejected bytes, no blanket fault bypass/reset-until-pass. Consider fresh
   request correlation and clearer receive-only closure wording without
   claiming either explains byte origin.
3. Repair demonstrated behavior, then separately authorize HIL acceptance.
   Comparing device UART egress to host ingress may still be needed for origin.
4. Return to S3 recording/S4 native binding and L1/L2 long storage/soak;
   TX-profile verification and servo power/actuator preflight stay separate.

Root cause remains open. This record grants no hardware permission and proves
neither indefinite recording nor generic TX. Bench images remain unchanged.

## Fault tree — what failed, and what did not

Analysis checkpoint: branch `codex/startup-fault-tree`, synchronized base
`870882b369d7ab2a71ece44b138b8ad434affce0` (PR #17 integrated).
Documentation only: explain the observed failure, competing causes and the
regression boundary. No new capture, repair, fixture promotion or authority
change. Acceptance: every causal claim has evidence or an uncertainty label;
tests distinguish current behavior from a future repair; Markdown/diff pass.

**Top event:** the 30-second receive-only session failed clean acceptance;
guarded control readiness was not established. The previous disabled-Arm UI
symptom is consistent with this mechanism, but this CLI capture is not a
reproduction of that earlier browser session or its missing original bytes.

```text
Clean acceptance fails [OBSERVED]
  AND
  ├─ Two malformed serial candidates enter the decoder [OBSERVED]
  │    OR: candidate origins below remain UNKNOWN
  │    ├─ Gateway emits incomplete/invalid or non-protocol bytes
  │    ├─ USB-UART/driver acquisition drops or transforms bytes
  │    └─ Earlier buffered fragments reach the newly opened reader
  └─ Existing fault policy latches the rejection [CONFIRMED in source/run]
       ├─ Arm would be refused; later capability does not clear the fault
       ├─ Live current status is invalidated; historical evidence retained
       └─ Bench returns failure even with later valid CAN observations
```

This AND describes the demonstrated path, not every possible reason a session
could fail. The origin branches are alternatives to investigate, not proven
exhaustive or mutually exclusive root causes. The safety latch is intentional;
rejecting these malformed candidates is correct, not evidence of a decoder bug.
No Arm was attempted in the capture; refusal is established by the existing
guard/source, not by a new physical control experiment.

### Evidence and discriminating checks

| Branch / claim | Evidence and status | Smallest useful check |
| --- | --- | --- |
| Malformed input reaches host decoder | First successful read has two zero-terminated candidates whose COBS length codes demand more data than present. Real-decoder replay rejects both at 1/2/4-byte fragmentation. Confirmed host ingress, not device egress. | Permanent lowest-layer replay and independently specified expected rejects. |
| Reader chunk boundaries alone cause corruption | Not supported: stream decoder accumulates through reads; changing fragmentation preserves both rejects. | Valid encoded packets fragmented the same ways must decode without faults. |
| One intact packet suffix on attachment | Insufficient alone: a suffix cannot have an internal zero delimiter; it cannot explain two invalid candidates before a valid packet. Multiple acquisition losses/fragments remain possible. | Offline fault-injected loss cases may show a possible mechanism, not identify the historical cause. |
| Device-side invalid emission or other UART writer | Unknown. Source builds full encoded packets before UART write, but does not attest the installed binary or exclude every runtime writer/partial emission. | Inspect serialization/write ownership; origin proof requires contemporaneous gateway UART egress compared with host ingress. |
| Bridge/driver loss, transformation or buffered fragments | Unknown. Capture wrapper starts after serial open; it cannot see earlier buffers, line-state changes or electrical UART bytes. | Inspect existing serial-open configuration without opening hardware; paired egress/ingress measurement needs separate HIL permission. |
| No capability reply / retry failure | Not observed here: matching report accepted by about 10.8 ms; no retry. ID 1 reuse prevents proving this new request caused the report. | Separate correlation tests with stale/wrong IDs; do not claim this explains the malformed prefix. |
| CAN electrical failure / ECU crash | Not established. 359 later CAN observations were received; no waveform or installed-firmware attestation. | Do not change termination or reflash based on a serial framing error alone. |
| Fault latch prevents readiness | Confirmed adapter/worker behavior: packet rejection latches fault; later valid traffic remains evidence, not restored authority. | Real-adapter/worker replay asserts valid tail retention, absent current status and Arm refusal. |
| Shutdown message proves a pending command | False inference: `can_close` refuses any fault. Captured writes contain only the capability request. | Later test distinct RX-only fault and uncertain control-write cases before adjusting wording. |

Source anchors: `GatewayPacketStreamDecoder::push` / `cobs_decode` in
`crates/cansim-physical/src/gateway_packet.rs`,
`Esp32H2GatewaySerial::read_once` / `require_observation_continuity` in
`crates/cansim-esp32-serial/src/lib.rs`,
`Esp32H2Duplex::poll` in `crates/cansim-esp32-serial/src/duplex.rs`, and
`can_close` in `crates/cansim-esp32-serial/examples/h2-duplex-bench.rs`.

### Regression before repair

1. Keep full originals local. Tiny original-derived prefix promotion still
   needs explicit approval under the [corpus policy](../engineering/trace-corpus-policy.md).
2. Add a deterministic codec test for exactly two framing rejects, then a
   generated valid capability/status tail; assert ordering and no lost tail.
   Label the combination original-derived prefix plus synthetic tail, not a
   complete original hardware replay. Sweep 1/2/4-byte reads and packet splits.
3. Feed the same scenario through the real serial adapter and existing worker
   with fake I/O/time. Assert capability retention, fault latch, historical
   status retention, invalidated current status, and no Arm/TX writes. Use the
   existing simulation/test infrastructure, not a new framework.
4. Near misses: clean fragmented startup is fault-free; damage after a valid
   handshake must still latch. Neither case opens physical hardware.
5. These characterization regressions should PASS today's correct rejection
   and safety behavior. A repair needs a separate RED test for agreed desired
   behavior and a demonstrated defect. Do not invent an expectation that
   malformed input should arm, or treat a passing replay as root-cause proof.

Next investigation is read-only serial-open and UART writer/serialization
inspection. If no discriminating mechanism emerges, retain the unknown origin
and propose paired measurement rather than retrying until green. Startup
acquisition/readiness policy remains a decision, not an implemented repair.

## Closure checks

All three documentation acceptance checks passed against the original local
artifacts and actual-decoder replay. Independent analysis confirmed chronology
and uncertainty; `cargo xtask docs` PASS (146 Markdown files), diff check PASS.
Only documentation/handoff is committed; no original capture or source change.
No repeated full suite for this evidence-only outcome. Inspect actual Git/PR
state on resumption before redoing integration or any physical action.

Fault-tree checkpoint: fresh read-only analysis independently confirmed correct
COBS rejection, the intended latch and the unresolved origin split. All three
analysis acceptance checks passed; `cargo xtask docs` PASS (146 Markdown files)
and diff check PASS. No production code, test fixture or hardware was changed.
