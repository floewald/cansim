import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";

interface StorageSettings {
  defaultDirectory: string;
  customDirectory: string | null;
  effectiveDirectory: string;
}

export function RecordingStorageSettings({ active }: { active: boolean }) {
  const [snapshot, setSnapshot] = useState<StorageSettings | null>(null);
  const [custom, setCustom] = useState(false);
  const [directory, setDirectory] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  const alive = useRef(true);
  const requested = useRef(false);
  const working = useRef(false);
  const sequence = useRef(0);

  const update = (settings: StorageSettings) => {
    setSnapshot(settings);
    setCustom(settings.customDirectory !== null);
    setDirectory(settings.customDirectory ?? settings.defaultDirectory);
  };
  const request = async (save: boolean, customDirectory: string | null = null) => {
    // A ref guards even two handler calls before React rerenders the disabled
    // controls. Settings owns no session and cannot start a recorder.
    if (browserPreview || working.current || !alive.current) return;
    working.current = true;
    const ticket = ++sequence.current;
    setBusy(true); setError(null); setSaved(false);
    try {
      const result = await invoke<StorageSettings>(save ? "save_recording_storage_settings" : "get_recording_storage_settings",
        save ? { customDirectory } : undefined);
      if (alive.current && sequence.current === ticket) {
        update(result); setSaved(save);
      }
    } catch (reason) {
      if (alive.current && sequence.current === ticket) setError(String(reason));
    } finally {
      if (alive.current && sequence.current === ticket) {
        working.current = false; setBusy(false);
      }
    }
  };

  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false; sequence.current++;
      // Also support development effect replay: a fresh read may replace the
      // cancelled request, but that old response cannot publish into it.
      requested.current = false; working.current = false;
    };
  }, []);
  useEffect(() => {
    if (active && !requested.current && !browserPreview) {
      requested.current = true;
      void request(false);
    }
  }, [active]);

  if (browserPreview) return <section className="wb-recording-settings" aria-label="Recording storage settings">
    <h2>Recording storage</h2>
    <p>Recording storage settings are unavailable in browser preview. Use the desktop app to select a local folder.</p>
  </section>;

  return <section className="wb-recording-settings" aria-label="Recording storage settings">
    <h2>Recording storage</h2>
    <p>App-managed default, with an optional custom folder. Future recordings only: existing files are not moved.</p>
    {snapshot && <dl className="wb-recording-paths">
      <dt>Default folder</dt><dd>{snapshot.defaultDirectory}</dd>
      <dt>Effective folder</dt><dd>{snapshot.effectiveDirectory}</dd>
    </dl>}
    <form aria-label="Recording storage" onSubmit={event => {
      event.preventDefault();
      return request(true, custom ? directory : null);
    }}>
      <label className="wb-recording-toggle"><input type="checkbox" aria-label="Use custom recording directory"
        checked={custom} disabled={busy || !snapshot}
        onChange={event => { setCustom(event.target.checked); setSaved(false); }}/>
        Use custom recording directory</label>
      <label className="wb-recording-directory">Custom folder
        <input type="text" aria-label="Custom recording directory" value={directory}
          disabled={busy || !snapshot || !custom}
          onChange={event => { setDirectory(event.target.value); setSaved(false); }}/>
      </label>
      <small>Absolute path on this computer. No ~ or environment-variable expansion. This setting does not check free space or folder writability.</small>
      <div className="wb-recording-actions">
        <button type="submit" disabled={busy || !snapshot || (custom && directory.length === 0)}>Save recording folder</button>
        <button type="button" disabled={busy || (!snapshot?.customDirectory && !error)} onClick={() => request(true, null)}>Restore default</button>
        {error && <button type="button" disabled={busy} onClick={() => request(false)}>Reload settings</button>}
      </div>
    </form>
    {busy && <p role="status">Reading or saving recording settings…</p>}
    {error && <p role="alert" className="error">Recording settings failed: {error}</p>}
    {saved && <p role="status">Saved. The folder preference applies to future recordings.</p>}
    <p>Capture controls are not connected to this preference yet. Saving a folder does not create recordings or open a device.</p>
  </section>;
}
