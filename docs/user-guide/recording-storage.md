# Recording storage settings

In the desktop app, open **Settings → Recording storage**.

The default is a Cansim-managed `recordings` folder below the operating system's
app-local-data directory. The Settings view displays its actual absolute path,
plus the effective path selected for future recordings.

To change it:

1. Enable **Use custom recording directory**.
2. Enter an absolute folder path on this computer.
3. Select **Save recording settings** and wait for the Saved confirmation.

For guarded-v2 traffic, also select **Maximum trace size (MiB)**,
**Total recording budget (MiB)** and **At trace limit**. Use positive whole MiB
(1MiB =1048576 bytes). Defaults are64MiB per trace,1024MiB total and **Stop
recording**. **Continue in next linked trace** preserves earlier traces under
the same total budget; it does not delete or overwrite them. Audit and diagnostic
files have separate bounds and are not charged to this optional traffic budget.

The preference persists across launches. **Restore default** clears the
folder override while preserving size fields; it does not delete or move files from the custom folder. A changed
preference must affect future recordings only, never redirect an active writer.
An empty, relative, NUL-containing or oversized path is refused. There is no
shell/environment expansion (`~` or `$HOME`) and no folder picker yet.

This setting does not create the selected folder or check its free space or
writability. A later capture-start operation must validate those conditions
before opening a source. Settings itself cannot connect to or arm hardware.

## Current boundary

The guarded-v2 monitor binds the directory and size policy when connecting with
**Record traffic from Connect** selected. Later Settings changes affect the next
recording only. Its owned `capture.csrs` is now a directory of linked segments;
copy the whole directory to preserve it. The saved inspector supports both new
directories and older finite files. Size-limit stops leave an incomplete prefix,
not an I/O failure, source Stop or audit detach. Finalization still requires
explicit source/resource/storage closure. The CLI/legacy finite tools keep their
own documented limits; these Settings do not silently migrate them. Browser preview deliberately
cannot read or save local preferences.

With **Record traffic from Connect** unchecked, the native monitor still uses
bounded rolling display history without the old whole-history stop. It does
not save a `capture.csrs`: older evicted observations cannot be reopened. Display
eviction is not CAN loss. Required command audit remains independent, and the
one-cycle Arm/target/Disarm limits do not change. This has software regression
coverage; representative load and long-duration hardware acceptance are pending.

Invalid, unsupported or oversized saved settings produce an error rather than
silently choosing a default. **Reload settings** retries a read; an explicit
**Restore default** can repair a malformed regular preference file. Filesystem
errors remain visible. A directory or symlink at the fixed preference-file
location is refused rather than overwritten.

Existing version1 folder preferences load with the new size defaults without
being rewritten. Explicit Save publishes version2 in the same preference location.
See the [native integration plan](../plans/native-growing-recording.md) for
software evidence and pending native-window/HIL/load checks.
