# Bounded servo panel authoring

Branch `codex/servo-panel-authoring` from synchronized main `97472d8` (PR128).
The user selected editor work after ARXML, multi-ECU CAN and virtual LIN, and
emphasized a usable servo demonstration and AI/API parity. An optional choice
between panel editing, topology editing and a strategy discussion was offered;
the working assumption is a small servo-panel template unless the user steers
otherwise.

## Outcome

In Bench, create a separate Cansim-owned virtual `motor-target-v1` panel from
the bundled two-preset template. Edit the panel title, two button labels and
their target ticks, validate against the existing application definition, and
explicitly save a new inert JSON workspace file. Reopen it using the existing
workspace reader and operate it as a fresh run; draft edits and saving do not
mutate, stop, replace or advance the active workspace. Saving a workspace is
separate from saving its recording. The first native save uses an explicit
absolute file path and create-new semantics, not silent overwrite; a native
file picker is a later usability improvement. A failed save reports failure
and retains the draft. Do not write Python source or imported Vector material.

The exact same inputs produce the same validated inert JSON through a
discoverable structured read-only API operation. Clients may persist those
bytes themselves; the server exposes no arbitrary file operation. Existing
virtual-control permission and owner/revision checks govern an explicit later
open. Preserve an unsaved recording or clearly refuse replacement until its
fate is decided; inspect the existing owner before selecting a guard. No new
physical operation, arbitrary widget model, generic network editor, LIN panel,
drag/drop designer or Python round-trip is claimed.

## Evidence matrix

| Claim | Focused evidence and near miss | Still unproven |
| --- | --- | --- |
| Draft uses real virtual servo bindings | Application contract runs both target buttons and links status to raw evidence; invalid text/target rejected. | Physical servo behavior. |
| Save creates a separate valid workspace | Adapter round-trip and real run; existing destination, symlink, relative path and partial-write failure are preserved/reported. | Resistance to hostile concurrent pathname changes. |
| Desktop and API use shared draft rules | Native producer fixture and actual MCP composition, including read-only access and invalid arguments. | General-purpose panel editing. |
| Replacement preserves unsaved evidence opportunity | Shared-owner tests for Open/New Run, failed/healthy, saved/memory-only, stale identity and busy cases; desktop/API composition tests for explicit discard. | Recovery of every failed attempt, filesystem deletion or durable audit. |
| Preview/save apply the intended values | Red-first queued and delayed handler tests plus named review closure. | Native visual accessibility and behavior on other desktop platforms. |

## Acceptance and AI/API impact

Deep lane for configuration ownership and file safety. Red-first application
and adapter tests verify typed input, 0–1000 target bounds, text/UTF-8 limits,
existing widget/action bindings, strict round-trip, invalid inputs and the real
reader. Saving must reject existing files/symlinks and invalid paths without
modifying the existing destination; failed/cancelled saves leave the draft and
active session intact. A native producer-generated fixture drives the frontend
preview test; actual shared-MCP composition checks equivalent JSON, read-only
access, revocation and no owner mutation. Exercise the saved file through the
real reader/owner and ensure no unsaved recording is silently lost. Explain
explicit named gaps rather than implying arbitrary workspace editing or server
filesystem access. Independent review covers ownership, file safety, validation,
recording/replacement and parity. Focused checks precede the core/native/
frontend gates with the Python virtual environment; visual macOS acceptance
depends on desktop availability and does not prove physical operation.

## Checkpoint

Read-only review found that current Open and New Run can replace a stopped
unsaved run, removing its clean-Save path. Attempt files may remain for
verified-prefix inspection, but recovery of all evidence is not guaranteed;
failed attempts cannot cleanly Save. The user approved protecting unsaved runs
and allowing explicit discard, including failed attempts. Implement that
choice at the shared owner with matching desktop and API behavior; discarded
does not mean the underlying attempt files have been deleted.

The independent draft implementation builds and validates the existing v2
servo template, previews it in Bench, and saves to a new absolute-path JSON
file without replacing an existing file or touching the current owner. MCP
returns the same inert JSON to read-only clients without writing a file. File
I/O runs on a blocking worker, and a failed partial write is reported as an
incomplete file that must be inspected. Preview and save race protections are
covered by frontend tests. This checkpoint does not open the saved workspace
automatically and does not settle the recording-replacement policy.

Focused application, local adapter, shared-MCP and native tests passed in the
Python virtual environment. The virtual-workspace frontend aggregate and build
passed; formatting and documentation link checks passed. The complete final
core/native/frontend gates and a native visual walkthrough remain for the
finished slice. Independent review identified blocking-I/O and stale-preview
risks and requested partial-write evidence; the fixes and final review closure
passed, including queued stale Preview, Save and destination handlers and
delayed replies. The full automation suite passed after updating
its tool-count expectation; its first run exposed an outdated expectation.

The approved replacement guard is implemented in the recording-owning
application facade. Open/New Run refuse a current unsaved attempt; explicit
discard requires the exact run token and revision, no active job and a
non-running session. It records an in-memory receipt, leaves attempt files and
metadata intact and prevents clean Save. Failed Start can leave Ready; it too
requires discard and replacement before Start. No attempt, saved attempt and
discarded attempt remain valid replacement cases. Desktop confirmation and the
virtual-control-only MCP operation use this same application policy.

Focused application, attached MCP and native tests cover replacement, discard,
failed Start/Save, stale identity, Busy and file retention. The frontend suite
also covers failed Ready, explicit confirmation, stale UI state and write-count
truth. Independent review passed with closure of a discarded-failure display
finding. The full core, native test/strict-lint and frontend gates passed against
code commit `8bf15c0` in the Python virtual environment. The Mac was locked, so
the native visual walkthrough remains pending; build and frontend tests do not
establish native rendering or accessibility. No physical operation is authorized.
