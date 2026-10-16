# Explicit guarded-result observation through the v2 host owner

Base synchronized `fa678ad` (PR #52); branch
`codex/session-v2-guarded-observer`. Software-only deep lane, first V2.3 guarded
host checkpoint. Preserve the existing RX-only default and single source owner.

## Outcome and acceptance

- Add an explicitly named guarded-evidence observer constructor to the existing
  finite owner. Reuse discovery, Start/Ready, bootstrap/read boundaries,
  retention, sequence, Stop and source reservation code; no second handshake.
- Select existing pure `CaptureAdmissionV2::new_guarded` only through that
  constructor. Current RX/CLI/background entrypoints retain RX-only behavior.
  No runtime mode switching or automatic profile/version fallback.
- Retain typed grants/acceptance/terminal/rejection/Unknown on the same horizon
  as RX. Propagate any TX-evidence concern into the owner's first-fault latch;
  healthy tail cannot restore it. TX results do not increment frame count.
- Observation of a grant/result is not host intent or permission. Outbound
  API remains Discover/Start/Stop only; add no Arm/target/Disarm method, command
  retry, live/native route or physical device access. A future guarded command
  owner must additionally match its own pending intent/dispatch/audit state.
- Whole finite receipts and existing archive/stream formats remain unchanged.
  Prove actual C producer → real owner → actual writer → reopened page, preserving
  both clocks/typed results. This is not complete command audit or new HIL.

| Boundary | Provider/consumer rule and near miss | Verification / non-claim |
| --- | --- | --- |
| C guarded output → real host owner | Exact Ready, RX/TX sequence and terminal/Stop correlation; RX default rejects TX and Unknown latches owner failure | Real C fixtures with 1/7/256-byte reads and derived wrong terminal; no platform command or physical acceptance |
| Owner → archive/page | Typed results, fault and confirmed/unconfirmed Stop survive | Real writer/reopen equality; no claim the host requested the observed command |
| Constructor → port | Explicit immutable observation mode, same reservation/close-before-release and capture-control writes only | Competing-owner refusal and decoded write kinds; no TX authority |

Red-first focused owner tests; existing RX owner and admission regressions stay
intact. One targeted read-only review for authority leakage/default-mode change,
TX fault propagation and composition truth. Stop at closed findings. Final
`cargo xtask check` once; no unchanged frontend/firmware/native/HIL suites.

## Checkpoint

- [x] Constructor/composition tests first failed on the missing API; four
  contract tests now cover actual C mixed RX/TX, RX-default refusal, Unknown
  and derived wrong terminal correlation, including archive/page reopen.
- [x] Shared owner mode selection and first-fault propagation. Mutation check
  removing the TX-concern arm fails when the producer ends exactly at Unknown;
  the restored guard passes. A later packet alone could mask missing immediate
  outer propagation, so both stopped-at-fault and healthy-tail variants remain.
- [x] Same targeted plan/diff review PASS, no actionable P1/P2. Four new
  observer contracts and all nine existing RX owner contracts pass.
- [x] Final `cargo xtask check` PASS: 546 Rust tests, formatting,
  warnings-denied lint and 196 Markdown checks. Log
  `/tmp/cansim-v2-guarded-observer-final.log`; diff/whitespace inspection PASS.
- GitHub integration follows under standing verified-slice approval; inspect
  actual Git/PR status before repeating it. Next is the pending-command/
  required-audit contract below, not another observer implementation.

No firmware build/flash, serial/analyser access, native UI, physical TX or
actuator action occurred. Real C fixtures are synthetic software evidence;
archive finalization does not prove healthy capture or that this host
originated the observed command. No load/long-duration/platform claim.

## Exact return point after integration

Next prepare the pending-command/required-audit contract, not another observer
or public generic sender. Reuse the existing codec and scoped admission:

- Bind one pending host intent to the current capture/configuration, request
  correlation and checked authority revision; incoming Grant/Accepted alone is
  not proof that this owner requested it. Preserve host versus device clocks.
- Define the mandatory audit acknowledgement barrier before a control write,
  retaining intent before dispatch and uncertainty on write/flush failure. Do
  not block intake on storage; revalidate scope/fault state after audit wait.
- Keep optional full trace independent. Trace Stop/failure cannot detach audit;
  audit failure inhibits new Arm/Move but not protocol-valid explicit Disarm.
- Test real C request/result production through the actual pending consumer,
  stale/foreign/duplicate outcomes, Unknown and a fault while queued/waiting for
  audit. No control retry or optimistic ECU-motion success.
- Select/version persisted host-intent/audit records before adding dispatch to
  a recorded owner. Existing archives/readers remain explicit and unchanged;
  no durability claim for an error fact that the failing disk could not save.

The recorded-control contract is the next slice's ready gate; this observer
deliberately cannot be promoted to TX by interpreting a recorded grant.
