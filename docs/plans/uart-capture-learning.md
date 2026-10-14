# UART capture learning note — 2026-10-11

Base: synchronized `main` / `origin/main` at `2179e22` (PR #20).
Branch: `codex/uart-capture-learning`.

## Bounded outcome

Explain the operator's saved PulseView capture using its screenshot, timing
exercises, an exact source-code reading route and repeatable offline commands.
Retain the actual UART success / missing ECU status distinction and safe pause
guidance. Fast-lane documentation slice; no production code changes, new
hardware access, reset/flash/control, automated decoder framework or raw trace
promotion. User requested screenshot-based learning documentation; only the
small supplied learning illustration is versioned.

## Acceptance checks

- Screenshot displays and its channel/direction/timing labels match the capture.
- Source links and named functions exist; offline CLI commands use saved names
  and skip device scanning.
- The existing codec/fragmentation examples pass without opening hardware.
- Claims distinguish pin bytes, host bytes, capabilities, absent motor status
  and still-unknown startup cause; shutdown is a recommendation, not an action.
- Markdown links and whitespace pass; original recordings stay ignored/local.

## Evidence and resumption

The prior offline comparison found 16 RX0 request bytes and 54 TX0 reply bytes
matching original successful diagnostic I/O. The host accepted one capability
but no motor status; run exit 1. This is not root-cause closure or CAN acceptance.
Full original capture: local ignored
`hil/artifacts/logic-analyser/2026-10-11/post-reset-1Isxzl/`.

Validation: `cargo xtask docs` PASS (154 Markdown files), `git diff --check`
PASS, six `gateway_packet_contract` checks PASS and the one selected serial
fragmentation check PASS. Both documented offline decoder invocations returned
the expected 16/54 bytes, without stderr warnings. Screenshot visually inspected;
source names/links checked, originals confirmed ignored. No full Rust gate was
needed for this documentation-only change. No serial port or device was opened.

Next hardware topic: missing ECU status, with fresh isolated-bench/identity/
ownership and actuator preflight; no retry until green. Product return point
remains S3 shared recording, S4 native migration and L1/L2 long capture/soak.

## Related restore checkpoint — 2026-10-14

Operator supplied local `hil/artifacts/logic-analyser/setup-uart-can.pvs` and
requested a reusable versioned setup. Same learning/setup outcome and branch;
no separate stacked feature branch. Preserve unrelated `docs/backlog.md` edits.

Source inspection found mixed raw-channel identities (old recording names for
UART versus numeric 2/3 for CAN). PulseView restores raw channels by internal
name, then decoder bindings by display name. Derived preset normalizes UART
groups/view keys to 0/1 and resets the stale zoom origin. Original stays local
unchanged. README separates preset from device selection and manual capture
rate/count; no automatic USB identity, discovery, acquisition or ESP action.

Acceptance: static fresh-device identities, four enabled channels, UART/CAN
bindings and serialized CAN bitrate/stop-bit values; original mismatch must
fail that check. Markdown/diff gates, focused source review and original-file
preservation. Actual GUI/device restore remains pending, not a claimed HIL pass.

Validation: `python3 hil/host/tests/pulseview-preset-contract.py` PASS; running
the same check against the original fails at missing numeric channel `[0]`,
as intended. `cargo xtask docs` PASS (155 Markdown files), `git diff --check`
PASS. Source review checked save/restore ordering and installed decoder defaults.
No production, PulseView-source or hardware changes; no full Rust gate required.
The unrelated backlog modification is excluded from this checkpoint commit.

### Operator-found restore defect

The first preset's numeric 0..7 keys were wrong. Operator screenshot showed
actual D-prefixed raw channels and unassigned decoder duplicates. Inspected
fx2lafw `api.c`: `channel_names_logic` supplies `D0`..`D7` to `sr_channel_new`;
PulseView retains those as internal names. The original static test asserted
our own mistaken model instead of that driver boundary.

Corrected regression failed on the committed preset at missing `[D0]` before
the correction. All eight raw groups and view keys now use D prefixes. This
repairs the demonstrated preset identity defect, not USB acquisition or CAN
reception. Live restore remains pending; preserve operator data, remove duplicate
decoder rows before one restore or use a new empty session after saving.

Corrected static check PASS, with a permanent numeric-key negative case;
Markdown gate (155 files) and diff check PASS. Driver naming and PulseView
restore ordering independently inspected, not inferred from the preset itself.
This is still not a native GUI restore proof. No acquisition or hardware access.

### Current-device export and unambiguous preset selection

Operator export `current-devices.pvs` (local original) confirms D0..D7 while
retaining default names, no decoder assignments and the old view offset. The
corrected preset parses with expected labels/bindings using real Qt 5.15.19
QSettings. This does not prove which file the GUI restored; do not blame the
operator or infer a PulseView restore defect from missing application alone.
Renamed the versioned preset to `cansim-live-uart-can-v2.pvs` with visible
`preset v2` decoder labels to discriminate file selection from restore failure.
Static positive/negative check and Markdown/diff checks pass; hardware untouched.

### Working operator export and cleanup

User saved `hil/config/pulseview/current-working-uart-can.pvs` and authorized
removal of superseded config attempts. Inspecting the native export and Qt
reader confirms correct D0..D3 names/enabled flags, D4..D7 disabled, one UART
decoder with RX0/TX0 assigned, one CAN decoder with gateway CRX and nominal
500000. Decoder labels were renamed cosmetically; the check now validates
bindings rather than requiring temporary `preset v2` display labels.

Keep that exact unmodified operator export as the single active preset. Remove
the provisional versioned v2 file (recoverable in Git). Archive only standalone
local `setup-uart-can.pvs` and `current-devices.pvs` under ignored
`hil/artifacts/logic-analyser/superseded-configs/2026-10-14/`; leave the older
waveform and its companion setup together, and all diagnostic evidence intact.
Static positive/negative check, Qt parsing, Markdown (155 files) and diff check
PASS. Fresh automatic restoration, USB capture and CAN traffic remain unproved;
no firmware, live session or hardware changes. Unrelated backlog edits excluded.

## Passive recording and reconnect check — 2026-10-14

The later authorized five-second CLI recording at `ce5bec2` was finalized and
reopened in a separate offline process: one capability, 49 status frames and
10 heartbeats, plus one retained `EventBeforeCapabilities` concern before the
capability report. Local originals and receipt remain ignored under
`hil/artifacts/recordings/2026-10-14/run-RVJqSa/`. This proves save/reopen for
that bounded run, not a clean startup or complete bus retention.

Offline source inspection distinguishes host reconnect from gateway reboot:

- `h1_gateway_session_init` starts disconnected, but a successful capability
  write activates the gateway. Host port closure alone is not a protocol
  disconnect message. The portable gateway stays active unless a write failure
  or explicit reinitialization changes that state.
- A new `GatewayReceiveSession` has no correlated scope. A payload-valid early
  event produces `EventBeforeCapabilities`; it does not become a CAN
  observation, establish scope or advance the sequence horizon. The subsequent
  correlated capability can establish scope and later frames can be retained.
- `LiveMotorH2State` separately latches every protocol fault as a source
  discontinuity. Later good capability/status facts do not clear that latch or
  make Arm/move safe. Offline historical receive-profile matching is not
  equivalent to control authority.

| Question | Evidence | Conclusion / remaining uncertainty |
| --- | --- | --- |
| Was the saved warning classified as corrupt framing? | `GatewayReceiveSession::metadata_rejection`, persisted concern #1. | No: the decoder classifies it as a valid event before correlated scope. Original ingress bytes were not retained by this recording. |
| Can a still-active gateway and a fresh host produce this ordering? | Gateway session/runtime source; `startup_valid_event_is_distinct_from_bad_envelope_and_cannot_poison_horizon`. | Supported mechanism, not proof of which queued event caused this hardware warning. |
| Do later frames erase the warning or restore guarded control? | Existing parser and live H2 fault-latch regressions. | No. Preserve the warning; do not weaken the guard. |
| Does this explain all older missing-frame incidents? | Older captures lack the same complete evidence. | Unknown; those incidents remain open. |

Focused offline verification: all 14 `gateway_device_payload::tests` pass,
including fresh-scope/reset, split reply, corrupt envelope, semantic near miss
and early-valid-event cases. The application regression
`live_h2_fault_survives_successful_tail_blocks_move_but_not_valid_disarm` also
passes. No new test framework, production repair, hardware retry or automatic
reset was needed. Next product slice is a separately planned physical
latest-message projection; integrate this learning/evidence branch first.
