import { useEffect, useState } from 'react';
import { invoke } from './desktopBridge';
import { VirtualGraphics } from './VirtualGraphics';
import type { Snapshot } from './VirtualMotorWorkspace';

export function DetachedVirtualGraphics() {
  const [report, setReport] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  useEffect(() => {
    let active = true, polling = false, invalid = false;
    const poll = async () => {
      if (!active || polling || invalid) return;
      polling = true;
      try {
        const next = await invoke<Snapshot>('get_detached_virtual_graphics', {});
        if (active && !invalid) setReport(previous => previous && BigInt(previous.revision) > BigInt(next.revision) ? previous : next);
      } catch (reason) {
        if (active) { invalid = true; setReport(null); setError(String(reason)); }
      } finally { polling = false; }
    };
    void poll(); const timer = window.setInterval(poll, 500);
    return () => { active = false; window.clearInterval(timer); };
  }, []);
  return <main className="card detached-virtual-graphics"><h1>Virtual graphics</h1>
    <p>Last settled snapshot; passive view, not live-source or freshness proof. Validity is checked on each read.</p>
    <button onClick={() => { setActionError(null); void invoke('redock_virtual_graphics', {}).catch(reason => setActionError(`Re-dock failed: ${String(reason)}`)); }}>Re-dock</button>
    {actionError && <p role="alert">{actionError}</p>}
    {error ? <p role="alert">Source unavailable: {error}</p> : report ? <VirtualGraphics report={report} selectedRaw={selected} onSelect={setSelected}/> : <p>Loading selected source…</p>}
  </main>;
}
