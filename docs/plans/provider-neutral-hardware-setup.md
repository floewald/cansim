# Provider-neutral CAN setup — first operational binding

## Outcome and boundaries

Branch `codex/provider-neutral-hardware-setup`, synchronized main base
`352322fe9f7e8c3000d772963bafc37f3454d572` (PR #91 integrated).
User approved provider-neutral configuration and logical-network/channel
bindings, connecting the existing ESP path and testing a second simulated
provider. No driver SDK, serial/analyser/HIL, firmware or actuator operation.

This first setup is process-local, not a project-file format or reconnect
identity. Keep up to 16 independent Classic CAN network bindings: network key,
provider key, opaque endpoint, channel and desired nominal bitrate. A network
is not an ECU; multiple ECUs can share its channel. Exact provider/endpoint/
channel collisions are refused; aliases/physical identity are not inferred.
Multiple definitions do not enable concurrent physical sessions.

## Acceptance

- Application owns validated configuration and monotonic revisions. Provider
  policies validate supported intent at the adapter edge, not observed device
  capability. No universal frame/send API, motor semantics or vendor settings
  blob. CAN FD negotiation and LIN remain separate protocol work.
- An installed ESP guarded-v2 policy permits only the existing fixed Classic
  500000/channel-0 profile. A simulated non-USB second provider exercises the
  same application model without serial strings or ESP protocol assumptions.
  Vector/custom entries are visibly unavailable, never fake working drivers.
- Explicit native configuration Get/Save/Remove operations cannot enumerate,
  open, configure or arm hardware. Failed/stale changes leave state intact;
  revision/bounds/provider/profile errors are distinct and descriptive.
- Hardware UI owns an explicit session-local binding editor, separate from
  read-only device inspection. Operate can explicitly refresh/select a binding
  and Connect through the existing guarded owner. Advanced explicit-port ESP
  connection stays available for compatibility, not as a generic provider path.
- Resolve an exact network/revision under the setup lock, copy immutable intent
  and release the lock before storage/open. Revalidate in native code, before
  any opener. No raw caller endpoint in the configured Connect request.
  Existing confirmations, storage preflight, single-owner lease, handshake,
  audit, one-use Arm/Disarm and command failure latches remain unchanged.
- Editing/removing configuration cannot retarget a running attempt. Retain its
  configured network label as start intent alongside its original endpoint;
  this is not firmware identity or a new recording-format field.
- No automatic discovery/Connect on mount, refresh, editing or navigation.
  Duplicate calls, late replies, uncertain save and unmount cannot publish stale
  setup or change current authority. Browser preview refuses native operations.

## Evidence and delivery

| Boundary | Evidence / nearest invalid | Non-claim |
| --- | --- | --- |
| Two provider policies → application setup | Red-first add/replace/remove/resolve, opaque non-USB endpoints, channel/profile/bounds/collision/stale refusals | Real second driver, stable hardware identity |
| Native setup → existing guarded owner | Actual C/scripted transport plus real audit; unknown/stale/profile refused before opener; setup edit cannot retarget old attempt | HIL, native window, concurrent physical adapters |
| Native DTO → actual editor/connection selector | Shared producer fixture, explicit events only, duplicate/stale/error/unmount/browser checks | OS device presence or readiness |

Deep lane: focused TDD and checkpoint commits, one targeted read-only review
for ownership/revision/authority and provider independence, then one final core,
native and reference frontend gate. No palette/docking work. Incident #86 stays
open; this slice does not repair the intermittent handshake fault.

## Resumption

Application and adapter red-first contracts PASS: two dissimilar provider
policies, opaque endpoints, revision and collision guards, profile/capacity
refusal and immutable resolved intent. Native configured Connect reuses the
existing guarded factory; actual-C/audit composition and strict DTO/atomic
configuration tests PASS. Real native setup DTO and exact UI Connect request
fixtures cross the editor/selector/monitor/native boundaries. Focused frontend
editor, selector, monitor and shell tests and reference build PASS; strict
native Clippy PASS. No actual hardware action was performed.

Implementation is in place; one targeted read-only completed-diff review PASS
with no actionable P1/P2 findings: provider independence, revision/lifetime
guards, immutable start intent and preserved guarded authority/source ownership.
Application/native and UI checkpoints remain on this one delivery branch.
Final verification PASS:

- Runtime code `fa7ce6a7a6e100b7d064d0e7de3371c83e760a8c` against integration
  base `352322fe9f7e8c3000d772963bafc37f3454d572`.
- `cargo xtask check`: 636 Rust tests, formatting/lint and 245 Markdown files.
- `cargo test --locked -p cansim-desktop --offline`: 80 tests.
- `cargo clippy --locked -p cansim-desktop --offline --all-targets -- -D warnings`.
- Reference Node24.21.0/npm11.19.0 clean install, build and full frontend aggregate.
  Its first run caught a missing `CanHardwareSetup` stub in the existing sliced
  App test; test-only commit `423287ef6bc7021d021ac19393173445110975ac` repaired
  that harness and the rerun passed. Runtime/Rust trees remain unchanged.
- Whitespace/diff and one targeted read-only review PASS. The unchanged npm
  lockfile advisory remains; no dependency upgrade or audit fix was applied.

Delivery: [PR #92](https://github.com/floewald/cansim/pull/92). Later receipt
changes are documentation only. Verify current head/base, integrate through
GitHub under the agreed policy and synchronize main before independent work.
No native window, OS runtime beyond this host, HIL, performance, exact firmware
identity, real second driver or incident #86 repair acceptance is claimed.
Focused entry:
`cargo test --locked -p cansim-application --test can_hardware_setup_contract`.
Later: saved project configuration, real second-driver discovery and receive
acceptance, CAN FD/LIN-specific settings and multi-owner operation—not hidden
extensions of the fixed ESP profile.
