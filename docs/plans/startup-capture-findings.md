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

## Closure checks

All three documentation acceptance checks passed against the original local
artifacts and actual-decoder replay. Independent analysis confirmed chronology
and uncertainty; `cargo xtask docs` PASS (146 Markdown files), diff check PASS.
Only documentation/handoff is committed; no original capture or source change.
No repeated full suite for this evidence-only outcome. Inspect actual Git/PR
state on resumption before redoing integration or any physical action.
