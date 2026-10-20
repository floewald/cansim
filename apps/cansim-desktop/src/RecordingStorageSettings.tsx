import { useEffect, useRef, useState } from "react";
import { browserPreview, invoke } from "./desktopBridge";

interface StorageSettings {
  defaultDirectory: string;
  customDirectory: string | null;
  effectiveDirectory: string;
  sizePolicy: { maxTraceMiB: string; maxRunMiB: string; atTraceLimit: "stop" | "continueLinked" };
}

export function RecordingStorageSettings({ active }: { active: boolean }) {
  const [snapshot, setSnapshot] = useState<StorageSettings | null>(null);
  const [custom, setCustom] = useState(false);
  const [directory, setDirectory] = useState("");
  const [traceMiB, setTraceMiB] = useState("64");
  const [runMiB, setRunMiB] = useState("1024");
  const [atLimit, setAtLimit] = useState<"stop" | "continueLinked">("stop");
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
    setTraceMiB(settings.sizePolicy.maxTraceMiB); setRunMiB(settings.sizePolicy.maxRunMiB); setAtLimit(settings.sizePolicy.atTraceLimit);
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
        save ? { customDirectory, sizePolicy: { maxTraceMiB: traceMiB, maxRunMiB: runMiB, atTraceLimit: atLimit } } : undefined);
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

  const validMiB = (value: string) => /^[1-9]\d{0,19}$/.test(value) && BigInt(value) <= ((1n << 64n) - 1n) / 1048576n;
  const validLimits = validMiB(traceMiB) && validMiB(runMiB);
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
      <label className="wb-recording-directory">Maximum trace size (MiB)
        <input aria-label="Maximum trace size (MiB)" inputMode="numeric" value={traceMiB} disabled={busy || !snapshot}
          onChange={event => { setTraceMiB(event.target.value); setSaved(false); }}/>
      </label>
      <label className="wb-recording-directory">Total recording budget (MiB)
        <input aria-label="Total recording budget (MiB)" inputMode="numeric" value={runMiB} disabled={busy || !snapshot}
          onChange={event => { setRunMiB(event.target.value); setSaved(false); }}/>
      </label>
      <label className="wb-recording-directory">At trace limit
        <select aria-label="At trace limit" value={atLimit} disabled={busy || !snapshot}
          onChange={event => { setAtLimit(event.target.value as "stop" | "continueLinked"); setSaved(false); }}>
          <option value="stop">Stop recording</option><option value="continueLinked">Continue in next linked trace</option>
        </select>
      </label>
      <small>Guarded-v2 traffic only. Whole MiB; total budget spans linked traces. Recording limits do not stop capture or detach command audit.</small>
      <div className="wb-recording-actions">
        <button type="submit" disabled={busy || !snapshot || !validLimits || (custom && directory.length === 0)}>Save recording settings</button>
        <button type="button" disabled={busy || (!snapshot?.customDirectory && !error)} onClick={() => request(true, null)}>Restore default</button>
        {error && <button type="button" disabled={busy} onClick={() => request(false)}>Reload settings</button>}
      </div>
    </form>
    {busy && <p role="status">Reading or saving recording settings…</p>}
    {error && <p role="alert" className="error">Recording settings failed: {error}</p>}
    {saved && <p role="status">Saved. These settings apply to future recordings.</p>}
  </section>;
}
