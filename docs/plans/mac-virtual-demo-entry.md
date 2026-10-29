# Mac virtual servo demo entry

Base: synchronized `main` at `18aeea3`. The user chose to present on their
Mac first and agreed to park the unmerged accessibility investigation at
`codex/virtual-workspace-ax-investigation` (`46e7bf2`). This independent branch
starts from main, does not depend on that checkpoint, and will integrate first;
the parked branch remains intact for later reconciliation against main.

## Outcome and acceptance

Provide one accurate, portable source-run route to launch and present the
software-only virtual servo, including Bench → Operate → Analysis and the
existing shared-desktop MCP route. Reconcile the stale developer and AI guide
claims. A presenter can locate the prerequisites and commands without a
machine-specific path, follow the existing first exercise, and distinguish
manual virtual time and saved evidence from physical testing. Existing API
tests and documented attached-client coverage verify the unchanged owner and
control boundary; the guide must not promise every AI host is compatible.

Check the launch and virtual entry on macOS when available, run the relevant
automation contract tests plus Markdown/diff gate, and obtain one independent
review focused on command/guide accuracy and misleading hardware or AI claims.
Keep evidence tied to the tested tree and record gaps. No packaging, Windows
support, accessibility fix, physical action, serial access or new API is in
scope. Existing unmerged accessibility evidence is preserved, not integrated
or claimed resolved.

## Verification in progress

On the base code with this documentation-only diff, the reference Node
24.21.0/npm 11.19.0 `npm ci` succeeded. `npm run tauri -- dev` started Vite and
the desktop executable. Because the computer-use app inventory did not expose
that bare executable, a temporary isolated app bundle containing the identical
debug binary connected to the same development server. It opened Bench, loaded
the bundled virtual example, and reached Operate Ready at 0 ms. This is a
source-launch/entry check, not a fresh-machine install or a second full run.
The complete native virtual Start → High → two Advances → Stop → Save →
review/open walkthrough was previously checked on the same code tree in the
[journey plan](virtual-servo-journey.md).

On the same code tree, `cargo test --locked -p cansim-automation --test
desktop_bridge --test background_recording_contract -- --test-threads=1`
passed five tests; the shared-tools, modern-protocol and MCP contract tests
passed 16. `stdio_composition` passed three real-process tests with Python
3.14.3 selected through a temporary virtual environment. These cover the
existing bridge, permission/revocation, shared owner, recording jobs and stdio
contracts, not an arbitrary AI vendor's client UI. Earlier official SDK
composition evidence remains in the recording plan. No physical controls or
serial endpoints were used.

Independent review of presenter/command and AI/physical-boundary accuracy found
three issues: accessible labels were mistaken for visible button text, the
developer guide still contradicted the Bench default and current docking, and
the prerequisite assumption was unclear. All three were corrected and the
reviewer confirmed closure. The Markdown/link and diff gate runs at the final
documentation boundary. No test claims physical or colleague acceptance.
