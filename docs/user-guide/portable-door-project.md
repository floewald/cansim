# Portable Door CAN project

`examples/door-project` is a bounded virtual example. Copy the whole folder to
another location and run from a terminal (build the CLI first with
`cargo build -p cansim-cli`):

```sh
target/debug/cansim-cli run configured-measurement --input examples/door-project --operations examples/door-project/lock.operations.json
```

On Windows, keep the full `Examples` folder next to `cansim-desktop.exe` in
a release kit. See the [PowerShell walkthrough](../development/getting-started.md#windows-x64-development-and-virtual-smoke-test).
For panel edits, run `python panel.py --output panel-new.json` and inspect the
output with `Get-FileHash panel.py,panel-new.json -Algorithm SHA256`. Keep LF
line endings when editing hashed files. The generator writes LF on every OS.

`project.json` names the bench, owned ARXML, generated panel JSON, and Python panel source with
relative paths and SHA-256 for the exact bytes. Missing, changed, invalid or
escaping references fail the entire load. Update the manifest digest after an
intentional source change and retry; never change the hash to accept unreviewed
content. Python is inert and is never executed by loading or running the folder.
To change the panel, edit `panel.py`, then explicitly run
`python3 panel.py --output panel-new.json` from the project folder. The generator
refuses to overwrite files. Review the generated JSON, change the `panel` path in
`project.json`, and update the `panel` and `panel_source` SHA-256 values (for
example, use `shasum -a 256 panel.py panel-new.json` on macOS). Open the folder
again. The loader validates the on-demand sender and named signal against the
bench and ARXML; the desktop shows the resulting title, control and value. The
bench JSON remains the executable network setup.

The JSON result includes the original observations and separate
`project.signal_samples`: the named message/signal, raw value, source, original
sequence, nanosecond virtual time, CAN ID, original bytes, and ARXML digest.
The public test-key lock request emits the fixture's configured reply `02 00`
on `0x302`; `Door.LockState` decodes its first byte as raw 2. This static reply
is a configured message, not independent proof of receiver or physical state.
Decisions link separately to the request. This is a finite virtual run, with no
hardware access. The decoder accepts only the repository's bounded ARXML CAN
profile, not arbitrary AUTOSAR files.

In the desktop Project menu, **Open project folder…** previews the same
validated files and applies the bench to the draft only after confirmation.
Failure leaves the draft and its prior binding untouched. Apply binds the
validated definition for the next configured run; editing the draft clears the
binding. The run freezes the definition, and its named samples link to original
trace rows. In **Project → Configuration source**, inspect the exact validated Python,
panel JSON, and original bench JSON alongside the current draft and their source
hashes. These are snapshots from import; viewing them does not reread or execute
files. Malformed UTF-8 in the Python source is rejected at import.

The binding is in memory only: reopen the folder after restarting or
opening a saved desktop project. The saved desktop project is separate from the
portable folder.
