# Rust gateway comparison experiment

Status: R1 RX and R2 first guarded hardware cycle pass,2026-10-26.

## Outcome and branch

User approves a receive-only Rust gateway first, followed by a separately
verified guarded-TX replacement. Use Rust on ESP-IDF to retain the SDK/driver
family; this is not a bare-metal rewrite or a claimed historical fault repair.
Independent branch `codex/rust-gateway-experiment` starts at synchronized
main/origin/main`0ef21183d4d703a6303cee6f09d11f81247bc437` in a separate worktree.
The unmerged servo branch`e879147` and its user edits remain untouched. No
cherry-pick of experimental diagnostics, push or merge is authorized.

## Scientific limit

Safe Rust prevents data races and many memory errors, not general timing
races, deadlocks, starvation, protocol mistakes, unsafe/FFI defects or driver
bugs. ESP-IDF/FreeRTOS remain C. A shared symptom narrows hypotheses but cannot
rule firmware out; a clean Rust run cannot prove the old C fault fixed.
The EN transient and task-progress interruption are separate observations.
No assumed watchdog reset, EN threshold crossing or hardware root cause.

## R1 — receive-only tracer

- Separate standalone Cargo package under`hil/firmware/rust-gateway`; no normal
  workspace/toolchain/default-profile change. Reuse the existing pure Rust
  packet/session/evidence codecs, not C runtime calls or a copied wire grammar.
  A single Rust owner implements capture lifecycle and bounded output ordering.
- Default host tests need no SDK. ESP binaries require an explicit feature;
  physical RX additionally requires a separate explicit feature. No application
  CAN transmission path, Arm, motor target or generic sender in R1. Normal CAN
  mode may ACK frames; RX-only never means electrically silent.
- UART0 GPIO1/3,115200/8N1,1024-byte RX ring, no application/bootloader logs.
  TWAI GPIO21/22,Classic500000, RX16, TX queue0; derive pins from the saved
  observed board file, not a new physical verification. Reject source faults,
  queue/sequence/epoch exhaustion and uncertain writes without recovery/retry.
- Exactly one loop owns UART, state, CAN receive and output. Bound UART work256
  bytes/pass, CAN32/pass and output6/pass. GPIO26 starts LOW and makes at most
  one edge after a completed loop when100ms elapsed, not on a timer/ISR and
  never catch-up edges. It is only a task witness, not full health/reset proof.
- Ready activates only after full local write. Old admitted evidence precedes
  Ready/Stopped. Exact retries retain immutable boundaries; stale/conflicting
  identities refuse before mutation. Partial write permanently fails output.
  Retention is four ordinary packets plus one reserved transition; no hidden
  unbounded queue. Malformed/unsupported requests never enable CAN TX.
- Keep the existing SDK revision`b774170ff46c393eeb5e495ea37936038d3f4f4f`
  (v5.5.5) where bindings support it. Stop/report incompatibility instead of
  silently choosing another SDK. Pin Rust/HAL/dependencies and retain lockfile.
  Compiler/build artifacts remain ignored/project-local; no shell-profile,
  global toolchain default, watchdog, security/eFuse or ECU changes.

## Evidence / decision gates

| Boundary / claim | Smallest evidence and near miss | Still unproven |
| --- | --- | --- |
| Rust runtime → real host | Existing C-produced golden framing/control bytes and actual Rust firmware output consumed by the real RX host owner; wrong boot/nonce, duplicate/conflicting Start/Stop, fragmentation and active replacement | UART/USB timing, source completeness |
| Runtime → output boundary | Partial write/overflow/source fault/exhaustion tests; activation only after full write, old prefix before new boundaries, no TX method | Driver/interrupt/controller behavior |
| Platform → image | Compile safe and physical-RX separately, pin SDK/compiler/config/source and hash every flash image; no flasher in initial tooling | Deployment or bootability on this board |
| GPIO26 witness | Supplied-clock unit tests for100ms gate, one edge after delay, backward clock/error disables, no catch-up | Electrical probe stability or whole-system health |

Use TDD for runtime/witness, then one targeted adversarial review of lifecycle
fences, boundedness and absence of R1 TX before final focused gates. No desktop
or normal-workspace behavior changes; their whole suites are not repeated for
this isolated experimental package. Run local Cargo tests/lint/format, image
build and docs/diff checks. Raw bench data stays local under the corpus policy.

## Physical comparison — pending, not permission

Before any flash/open, ask for fresh gateway0001/ECU6 identity/port, isolated
500k wiring/shared ground/termination, servo absent/unpowered, actual probe map,
power state and serial ownership. The latest historical setup removed all
analyser leads and had a scope onGPIO26; do not infer reattachment or readiness.
Use the same receive-only host opening/capture for C and Rust, with original
host bytes and analyser capture around it. One bounded trial per approved image;
stop/preserve the first fault, no retries to green. Record SDK/config/pacing and
instrumentation differences: this is not a pure language-only A/B experiment.
Flash/reset can trigger the scope and need their own boundaries. Restoration
is explicit, consumes exact saved images and needs approval; never rebuild them.

Read-only inspection confirms both C image sets have all three image hashes
matching their manifests in the original worktree's local evidence:

- Normal guarded-v2: source`0ef2118`, app`63f8d9c8`, under
  `target/cansim/main-gateway-restore-20261024-ok1Xjj/image/`.
- Last historical task-witness diagnostic: source`ce68040`, app`42d26756`, under
  `target/cansim/task-witness-redeploy-20261025-mo05swu1/B/`.

These files are available restoration inputs, not proof of current device state
or a newly tested restoration. The new worktree does not copy/overwrite them.

## R2 — guarded sending

After R1 software and separately authorized receive HIL, implement the existing
full-scope Start/Arm/grant/expiry/one-target/Disarm/Stop contract, final enqueue
checks, single-shot controller outcomes and truthful Unknown quarantine. Reuse
the existing host mandatory audit; no generic CAN sender or relaxed guards.
Actual producer/consumer tests and controller-admission near misses precede
any physical TX. HIL transmission requires its own fresh explicit approval;
servo output remains disconnected. R2 is a distinct profile, never part of
R1's RX image or an inferred TX capability from discovery.

### R2 execution scope — authorized after R1,2026-10-26

User now authorizes implementation, reviewed source-bound flash and unattended
verification with the HIL unchanged. Keep the same branch/outcome; no push/merge
or ECU changes. No retry-until-green: stop/preserve an unexpected physical fault.
Use one explicit `physical-guarded` profile, mutually exclusive with RX, while
safe/RX remain no-application-TX. Software state and fixed output stay Rust;
ESP-IDF remains the pinned driver underneath. No arbitrary-frame sender.

Reuse RX transition/outbox ownership, with real staged-transition preflight,
one pending intent, one controller identity and at most one failed-Discover
slot. Add30s scoped counter/epoch grants, one-use intent, final fresh-time expiry,
old-intent cancellation before Ready/Stopped, and Unknown that never retires
controller work. Source failure alone may report Failed through the sole UART
owner; partial ordinary/diagnostic writes cannot reopen output. Preserve the
between-edge witness guard and retain explicit first-error/alert diagnostics.

Deep-lane software acceptance: red-first policy/fence/clock/capacity/unknown
near misses, actual guarded host/admission composition, single-shot controller
binding and old-alert draining before dispatch, then one targeted adversarial
review and focused native/cross-build/image/docs gates. Build receipts bind
TX-enabled profile separately; no profile substitution or relaxed audit.

Authorized hardware sequence after software acceptance: validate exact guarded
bundle, role/port/ownership and unchanged isolated500k bench with servo absent;
one gateway-only flash, one bounded receive check, then one existing audited
500-tick fixed cycle if healthy. ECU6 untouched, analyser removed, scope off.
No motor-motion/EN/reset-timing claim; retain original bounded host evidence,
required audit and Stop disposition. No extra reset/reflash/open after a fault.
Restoration needs explicit agreement; leave/report the actual installed image.

## Current checkpoint

R1 runtime and build-only tooling are implemented. Red-first regressions cover
session/output boundaries, event-horizon exhaustion, exact SDK idle mapping,
Classic frame validation and witness timing. Native checks pass: one runtime
unit test, nine runtime integration tests and one actual-host composition test;
strict native Clippy/format, two Python packaging tests and fifteen xtask tests.
The targeted adversarial review found a between-edge backward-clock witness
defect; its failing regression and separate last-sample guard repair it.

Both safe and explicit RX profiles compile for ESP32. The development RX
bundle uses the actual final Rust ELF, matching bootloader/partition/config,
valid esptool image checksums and no linked application TWAI transmit function.
Generated watchdog/CPU settings match saved C; task stack and loop/HAL behavior
remain explicit comparison differences. Linker output includes ldproxy's
informational stderr warning; no warning-free cross-build claim is made.

Clean source-bound safe/RX bundles now pass at`1615a70`, including final Rust
app partition fit and image-format validation. Their manifests bind source and
all images. The RX app SHA256 begins`f2e9b76f`; saved C inputs remain unchanged.

Fresh operator confirmation permits one gateway0001 flash and one20s RX
opening with ECU6 unchanged, isolated500k/shared ground, servo disconnected,
analyser removed and scope off. Both exit0:240 frames, confirmed Stopped,
no host-reported fault or omitted records/bytes. Original I/O retains1718
events/21430 bytes, truncation=None, export finished. Local raw artifacts stay
ignored at`hil/artifacts/rust-rx-first-20261026-bpB9Zy/`; no raw bench bytes
are promoted. Ports released; gateway left on the exact Rust RX image.
This single behavior-only run does not reproduce the old silence, establish
EN/reset timing, validate GPIO26 liveness or prove the intermittent fault fixed.
No ECU opening/flash, Arm, application CAN TX, retry or restoration occurred.
R2 software is now eligible; new physical actions need their own preflight.
R2 and incident root cause remain open.
The servo-demo worktree and saved C restoration inputs are preserved separately.

R2 software now implements Rust-owned grants/controller fences and source-only
Failed diagnostics through the shared RX reducer/outbox.24 native tests cover
the actual audited host/storage with the real Rust peer, semantic malformed
requests, final expiry, cancellation/floors, one-use and wrong completion IDs,
Unknown, first-fault and partial/SDK write errors. Three packaging tests check
profile-symbol/config/layout refusal; strict native Clippy/format pass.
The guarded ESP32 development image compiles and fits the partition. One
targeted review found an SDK-error diagnostic retry; its red-first regression,
permanent lane-close fix and the same reviewer's closure pass are complete.

Reviewed R2 source`c8f849a` has clean source-bound safe/RX/guarded bundles;
all actual final Rust images fit and pass offline format checks. Only guarded
links TWAI transmit. Guarded app SHA256 begins`e03f5bd5`,417872 bytes. CPU/
watchdogs remain unchanged; no global toolchain or normal product default change.

Under the user's unchanged-HIL flash/TX authorization, one gateway0001 flash,
five-second receive check and one audited500-tick cycle all exit0 first attempt.
RX:60 frames, clean Stop, no fault/omissions/truncation. Guarded cycle:
Grant→Accepted→ControllerSuccess→Disarmed→clean Stopped;3 CAN frames and74
original owner records, no reported fault/omissions. Required audit11/11 and
optional trace74/74 finalize. Existing offline readers independently reopen
Finalized11-entry audit (3 intents/3 dispatches and the four TX outcomes) and
all74 trace records with clean source summary. Retained status target500 ticks
is ECU CAN observation, not measured shaft position or independent command ACK.
Same reported boot/epoch1→2 is scope evidence, not analogue reset timing.

Raw local originals remain ignored in
`hil/artifacts/rust-guarded-first-20261026-fuKajn/`; no bench bytes promoted.
Gateway is left on the exact guarded image; ECU6 untouched, servo disconnected,
analyser removed, scope off, serial ports released. No retry, extra reset,
restoration or further hardware action. This is one low-rate fixed-target
acceptance, not arbitrary TX/native UI/soak/actuator proof or incident#86 closure.
The silence did not reproduce; cause remains unknown. Next decision: integration
and separately bounded comparison/servo-demo acceptance, not more automatic runs.
