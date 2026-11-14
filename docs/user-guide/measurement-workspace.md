# Measurement workspace

**UI route:** this guide describes the explicit legacy tool shell, launched with
`npm run tauri -- dev --config tauri.legacy.conf.json` from `apps/cansim-desktop`.
For the default Bench → Tickets → Run UI, use the
[engineering workbench guide](workbench-reset.md). Each native process has its
own runtime; opening this shell grants no hardware access.

Operate now separates the normal working surface from recordings and detailed
diagnostics. This is the fixed guarded-v2 ESP bench, not a general physical
rest-bus scheduler or evidence that the intermittent gateway incident is fixed.

## Configure once, start deliberately

1. In Hardware, refresh CAN bindings. Find serial endpoints if needed, select
   the complete endpoint, choose the supported provider/channel/bitrate, then
   save the binding. USB descriptions do not establish gateway/ECU roles.
2. In Operate, refresh bindings and select that channel. Alternatively expand
   Connection / demo setup to find/select or enter a complete manual endpoint.
3. Press Start measurement. Review the endpoint and isolated bench declaration,
   then Start on this isolated bench. Cancel sends nothing. This replaces the
   routine CAN/servo-disconnected checkbox wall; it is still a fresh physical
   declaration, not a saved assumption about current wiring.
4. Use Charts and controls. Start opens capture only. The fixed demo still needs
   explicit Arm, one target and Disarm before another cycle; it stays connected.
   Bind the generated workspace actions before the first Arm to use its panel.
5. Press Stop measurement. Native code requests capture Stop, joins/releases the
   source, exports bounded diagnostics and attempts eligible file completion.
   There is no hidden Arm, target, Disarm, reconnect or UI retry.

No generic Active simulation mode is introduced here. Powered servo operation
still requires the separate complete preflight in Connection / demo setup,
fresh matching GPIO/image declarations, neutral-first operation and independent
physical power-off. Stop/Disarm/link loss is not actuator-stop or power-off proof.
The disconnected policy requires the servo to be physically disconnected and
unpowered; a connected-but-unpowered servo is not a supported policy. A future
monitor-only policy for that setup must enforce its control restrictions in the
native owner, not merely hide buttons.

## Charts, recordings and diagnostics

The live view places the received-sample chart beside the demo controls, above
a bounded raw trace. **Layout** adjusts the control width and trace height,
and places host demo controls left or right of the chart. **Restore measurement
layout** resets that presentation only (right side,32% width,190px trace);
the trace can also be resized vertically. These changes affect presentation
only. Chart markers/raw-row selection retain their existing source references.
Narrow windows stack panes rather than compressing controls illegibly.
Layout choices never open a source, Arm, alter a copied panel/target or reset
its fault latch. Physical detached windows and saved layout preferences remain
separate follow-ups; a virtual graphics window cannot stand in for them.

Recordings contains file-completion receipts and one saved-recording inspector.
Diagnostics contains original clocks/correlation, command history, diagnostic
paths and the individual lifecycle/recovery controls. Switching views keeps
the same owner and never opens, stops, arms or replays anything.

The toolbar/status strip distinguishes source state, resources, trace/audit
finalization, actual capture Stop and actual Disarm evidence. A failed/lost Stop
reply is not success and does not retry automatically. New Arm/target remains
blocked; inspect owned attempts/Diagnostics and use explicit recovery controls.
Finalized files can still describe a failed or Stop-unconfirmed source.

## Development evidence defaults

Traffic recording and serial diagnostics default on for new Operate starts.
Traffic uses the immutable size/run policy selected in
[Settings](recording-storage.md). Optional traffic failure/limit is separate
from required command audit and does not silently stop an otherwise healthy
capture. No automatic deletion or upload is added.

Serial I/O diagnostics remain only a 4096-event/64-KiB/30-second prefix from
observer creation, not continuous UART recording. Truncation and export errors
are shown in Diagnostics; export follows setup failure or source join. Required
command audit has its separate 64-MiB budget. More evidence is not unlimited disk.

Full docking, saved layouts and detached OS windows remain follow-ups. The
native measurement owner remains independent of these panes.
