# Open and save offline trace files

**UI route:** this guide describes the explicit legacy tool shell, launched with
`npm run tauri -- dev --config tauri.legacy.conf.json` from `apps/cansim-desktop`.
For the default Bench → Tickets → Run UI, use the
[engineering workbench guide](workbench-reset.md). Each native process has its
own runtime; opening this shell grants no hardware access.

In **Bench**, expand **Offline trace files**. Choose an `.asc` or `.blf` file,
then select **Inspect ASC/BLF**. ASC can also be pasted as text. Loading a file
selects its format; changing the format clears the previous source and results.
The current profiles accept at most 32768 bytes and 64 frames. Unsupported
versions/events or damaged input produce an error, not a partial success.

The table shows the complete frame identity, channel, direction, nanosecond
offset and original source reference. ASC references are text lines. BLF
references identify a container's offset in the original file and an object's
index/offset in its **decompressed** contents. They are not absolute byte offsets
into compressed input. External capture completeness and Rx/Tx acknowledgement
are unknown; these files are separate from live workspace evidence.

Review **Frames-only export losses**, then choose **Export frames only — accept
listed losses**. This prepares normalized output; it has not saved anything.
Select **Save new ASC/BLF file…** to choose a destination in the native Save
dialog. Use a new filename with the selected extension. An existing file or
symlink is refused even if the operating system offers a replacement prompt.
The imported original is never overwritten by this action.

Cancellation explicitly says no file was created. A successful save displays
its path. Errors remain visible; an uncertain publication error may require
checking the destination before choosing another name. Export is recomputed
from the inspected immutable source and its digest is checked before the dialog.
During saving, source controls are disabled. Closing the view does not cancel a
save already confirmed in the operating-system dialog.

The writer syncs a temporary file in the destination directory, then publishes
without replacing an existing name. This is not a promise of directory metadata
surviving a power failure. No replay, session start or physical transmission is
performed. Supported metadata and omissions are detailed in the
[ASC profile](asc-interchange.md) and [BLF profile](blf-interchange.md).

## AI and script clients

`cansim_asc_inspect` / `cansim_asc_export` and `cansim_blf_inspect` /
`cansim_blf_export` call the same services as the UI. They return structured
inspection plus generated text/base64 bytes; `saved: false` means exactly that.
The AI client chooses whether/where to persist these bytes using its own local
filesystem permissions. The read-only MCP server does not receive arbitrary
file-write authority or open desktop dialogs. See each profile's command-line
example for the same bounded import/export operations.
