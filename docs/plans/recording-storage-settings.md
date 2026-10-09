# Recording storage setting — bounded R2 checkpoint

## Decision and base

The user selected an app-managed default recording directory with an override
in Settings. Continue `codex/hil-fault-bench` from `f2a0b10`; main integration
still awaits approval. Use the delivery harness's deep lane for the filesystem
preference boundary, not a general settings framework.

Outcome: native Settings displays the default/effective directory, saves a
custom absolute directory and restores the default. The preference persists
across launches. No capture, file picker, arbitrary artifact-open, directory
migration, hardware access or recording-file change in this checkpoint.

## Boundaries

- Application policy resolves a host-injected absolute default and optional
  absolute override. Empty/relative/NUL/oversized path strings are refused.
  No shell or environment expansion; native platform path rules apply.
- Desktop owns OS app-local-data/config resolution and a small versioned JSON
  preference. Default recordings live below app-local-data, not inside Git.
  Only missing settings means default: malformed/unsupported/oversized settings
  report unavailable, not a silent reset. The settings file itself is not
  selectable by the frontend.
- Save validates before writing, stages a new local file, syncs it and renames
  over the fixed preference file. Failure does not report success. No universal
  power-loss guarantee; no overwrite of recording artifacts. Bound read size.
  Refuse non-regular/symlink preference files. Concurrent native requests use
  a dedicated lock, off the window event thread and outside session locks.
- Settings reads only on first opening the Settings view. Save/reset are
  explicit. Pending work disables duplicate actions; late/unmounted replies
  cannot update the view. Browser preview has no settings persistence/native
  fallback and clearly labels it unavailable.
- Changing the preference affects future captures only. It neither moves files
  nor changes an active capture's bound destination. The selected directory is
  not created or checked for writability here; future capture-start preflight
  must check storage availability before opening a source.

## Evidence

| Claim | Focused check | Near miss | Not proved |
| --- | --- | --- | --- |
| Default/override is application-owned | Policy contract tests | Relative, empty, NUL, oversized input; original snapshot unchanged | Directory writable/free space |
| Persistence is bounded and honest | Native temporary-file tests and DTO JSON shape | Malformed/version/size, failed publish, symlink | Cross-platform native runtime or power loss |
| Settings provides explicit control | Real component with controlled desktop responses; shell/bridge regression; frontend build | Failed save preserves effective path, duplicate action, unmount | Native render/HIL |
| No capture side effects | Narrow command/input inspection; preview refusal test | Unsupported preview settings request | Real Start/Stop recording |

## Workflow / resume

- [x] One read-only adversarial plan review: preference trust, false save success
  and unintended capture/path mutation. Stop on PASS or actionable findings.
- [x] Red-first policy/component tests, native storage tests, bounded implementation.
- [x] Focused application and desktop Rust tests, settings/shell/bridge tests,
  frontend build, relevant lint, docs and diff checks.
- [x] Update current work/architecture and prepare verified commit/push; no main merge.

Next command: `cargo test -p cansim-application --test recording_storage_settings_contract`.
Next slice: application-owned finite recording workspace and UI controls using
this preference at start, with virtual/fake acceptance before physical capture.

Plan review passed with no actionable P1/P2 findings. Three application policy
contracts and six native temporary-file/serialization tests pass. Component
tests cover hidden/read-once behavior, defaults/custom/reset, failed save and
explicit repair, duplicate-submit guard, unmount and effect-replay stale replies.
Browser bridge tests explicitly refuse both preference commands. Native tests
use temporary directories only; no real user preference or hardware was opened.

The persistence size bound includes JSON's worst-case escape expansion so a
maximum accepted path can also be reopened. This is a bounded local settings
adapter, not a general configuration migration framework. There is no folder
picker and no capture-directory creation/availability check in this checkpoint.

Final checkpoint gate: three policy tests, all 24 desktop Rust tests,
application/desktop all-target Clippy with warnings denied, settings/shell/bridge
and latest-message frontend regressions, TypeScript/Vite build, Rust formatting,
126-file docs validation and whitespace checks passed. This internal R2 settings
checkpoint used the focused gate, not another whole-workspace recording run.
Native-window, other-OS runtime and hardware acceptance remain unproven.
