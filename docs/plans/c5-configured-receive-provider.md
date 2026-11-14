# Configured C5 wire3 receive provider

Start from synchronized main after PR157. The physical twenty-frame receipt is
accepted with the recorded decoder limitation. Next software slice connects
provider-neutral desired configuration to the already-tested shared worker;
no new hardware run, native activation, MCP permission or transmit route.

The current binding model contains only a nominal bitrate. Add an explicit FD
constructor/data-rate field while preserving existing Classic construction. The
existing guarded-v2 policy must reject FD intent. A distinct C5 receive provider
accepts only channel 0, 500k nominal/2M data. No fallback and no device capability
claim: configuration is selected intent, handshake remains the observed check.

Resolve an exact network/setup revision into an immutable C5 selection before
any source factory. Configuration edits cannot retarget that resolved selection.
Production start constructs the fixed receive config, fresh correlation nonce,
monotonic clock and strict serial adapter; it delegates all protocol/lifecycle/
lease/page/export behavior to the shared background owner. An injected-source
seam exercises the same selection/start composition with actual SDK fixture
bytes. No cloned UI or AI handshake logic, no extra worker/owner hierarchy.

Acceptance, red first: Classic remains unchanged; zero FD rate rejected; C5
wrong/missing data rate, wrong channel/provider/nominal rate rejected; stale
selection fails; editing setup does not retarget an old immutable selection;
invalid nonce/lifetime or an occupied shared registry refuses before opener;
actual selected endpoint/SDK bytes reach FD64 receipt and exact archive reopen.
One bounded review of profile/selection/ownership, focused application/adapter
checks then final core/docs gate. Native DTO/storage/UI and public MCP activation
are deliberately not enabled by this seam; their next slice must preserve the
FD field and explicit physical selection/authority instead of reusing guarded-v2.

## Evidence and automation boundary

| Boundary | Evidence / nearest refusal | Still unproven |
| --- | --- | --- |
| Application intent → provider | Classic/FD construction, zero rates; exact C5 profile, both provider directions, stale/network refusal | Device presence or compatibility |
| Immutable selection → shared owner | Selected endpoint, invalid nonce/lifetime and occupied shared lease before factory | Physical authority or OS-wide exclusion |
| Actual SDK bytes → worker → archive | Two FD64 frames, confirmed Stop and exact strict reopen | New HIL, native rendering, public MCP activation |

The native setup's private `CanHardwareSetup` admits only guarded-v2 in save,
replace and resolve; its DTO input always constructs Classic. FD therefore
cannot reach the legacy nominal-only output conversion. Do not register C5
there until the DTO/storage migration preserves both rates. This is an
inspection claim plus guarded-provider rejection tests, not native FD support.

AI/API impact: bounded deferral under the existing C5 product receive work in
[backlog](../backlog.md). Both clients can compose this same selection/worker;
public native/MCP activation still requires explicit physical scope, structured
FD profile roundtrip, shared status/page/export and equivalent unauthorized/stale
refusal tests. No GUI-only capability or virtual-control permission reuse.

Focused application/provider tests and bounded independent diff review pass.
The review inspected profile isolation, immutable intent, pre-opener ownership
and the native migration gap. Final `cargo xtask check` passes: formatting, strict lint, core tests and
361 Markdown files (local log `/tmp/c5-configured-final.log`). No hardware or
native/UI acceptance is claimed.
