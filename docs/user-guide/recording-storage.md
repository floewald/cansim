# Recording storage settings

In the desktop app, open **Settings → Recording storage**.

The default is a Cansim-managed `recordings` folder below the operating system's
app-local-data directory. The Settings view displays its actual absolute path,
plus the effective path selected for future recordings.

To change it:

1. Enable **Use custom recording directory**.
2. Enter an absolute folder path on this computer.
3. Select **Save recording folder** and wait for the Saved confirmation.

The preference persists across launches. **Restore default** clears the
override; it does not delete or move files from the custom folder. A changed
preference must affect future recordings only, never redirect an active writer.
An empty, relative, NUL-containing or oversized path is refused. There is no
shell/environment expansion (`~` or `$HOME`) and no folder picker yet.

This setting does not create the selected folder or check its free space or
writability. A later capture-start operation must validate those conditions
before opening a source. Settings itself cannot connect to or arm hardware.

## Current boundary

The storage preference is implemented; native recording Start/Stop controls
are not connected to it yet. Existing CLI destinations and the fixed
development recording inspector remain unchanged. Browser preview deliberately
cannot read or save local preferences.

Invalid, unsupported or oversized saved settings produce an error rather than
silently choosing a default. **Reload settings** retries a read; an explicit
**Restore default** can repair a malformed regular preference file. Filesystem
errors remain visible. A directory or symlink at the fixed preference-file
location is refused rather than overwritten.

See the [implementation plan](../plans/recording-storage-settings.md) for the
bounded tests and the [finite recording controls](../plans/finite-recording-controls.md)
for the next runtime boundary.
