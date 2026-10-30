import { useEffect, useRef, useState } from 'react';
import { invoke } from './desktopBridge';

type Report = {
  network_id: string; source_participant: string; source_port: string; definition_digest: string; channel_path: string; sequence: string; at_ns: string; endpoint: string; capture_point: string; provenance: {kind: string; id: string}; caused_by_tx: string | null;
  frame: {identifier: number; identifier_format: string; frame_form: string; dlc: number; data: number[]; bit_rate_switch: boolean | null; error_state_indicator: string | null};
  decode: {kind: string; message_name: string; reason?: string; samples: {signal_name: string; raw_value: string; physical_value: {numerator: string; denominator: string; display: string; unit: string | null} | null}[]};
};

export function VirtualFdArxmlDemo({onStatusChange}: {onStatusChange?: (status: string | null) => void}) {
  const [result, setResult] = useState<Report | null>(null), [busy, setBusy] = useState(false), [error, setError] = useState<string | null>(null);
  const pending = useRef(false), mounted = useRef(false);
  useEffect(() => {mounted.current = true; return () => {mounted.current = false;};}, []);
  useEffect(() => {onStatusChange?.(busy ? 'CAN FD example: running' : error ? `CAN FD example: ${error}` : null);}, [busy, error, onStatusChange]);
  async function run() {
    if (pending.current) return;
    pending.current = true; setBusy(true); setError(null); setResult(null);
    try {const report = await invoke<Report>('run_virtual_fd_arxml_demo', {}); if (mounted.current) setResult(report);}
    catch (reason) {if (mounted.current) setError(String(reason));}
    finally {pending.current = false; if (mounted.current) setBusy(false);}
  }
  return <section aria-label="Virtual CAN FD ARXML example">
    <h3>Virtual CAN FD ARXML example</h3>
    <p>Run one isolated virtual CAN FD frame and decode it with the bundled synthetic matrix. This does not change the active workspace, create a recording, connect hardware, or establish physical timing. It is not ECU data.</p>
    <button onClick={() => void run()} disabled={busy}>Run virtual CAN FD example</button>
    {busy && <p role="status">Running virtual CAN FD example…</p>}
    {error && <p role="alert" className="error">Virtual CAN FD example: {error}</p>}
    {result && <div aria-label="Virtual CAN FD ARXML result">
      <p>Definition digest <code>{result.definition_digest}</code> · channel {result.channel_path}</p>
      <h4>Original virtual frame #{result.sequence}</h4>
      <p>{result.at_ns} ns · {result.network_id} · {result.source_participant}/{result.source_port} · {result.frame.identifier_format} · 0x{result.frame.identifier.toString(16).toUpperCase()} · {result.frame.frame_form === 'fd_data' ? 'CAN FD data' : result.frame.frame_form} · DLC {result.frame.dlc} · {result.frame.data.length} bytes</p>
      <p>Bit rate switch: {result.frame.bit_rate_switch == null ? 'unavailable' : result.frame.bit_rate_switch ? 'on' : 'off'} · Error state indicator: {result.frame.error_state_indicator ?? 'unavailable'}</p>
      <p>Endpoint {result.endpoint} · {result.capture_point} · {result.provenance.kind} {result.provenance.id}{result.caused_by_tx != null ? ` · caused by transmission ${result.caused_by_tx}` : ''}</p>
      <p>Original bytes: <code>{result.frame.data.map(byte=>byte.toString(16).padStart(2,'0')).join(' ')}</code></p>
      <h4>Matrix interpretation of frame #{result.sequence}</h4>
      {result.decode.kind === 'decoded' ? <><p>{result.decode.message_name}</p><ul>{result.decode.samples.map(sample=><li key={sample.signal_name}>{sample.signal_name}: raw {sample.raw_value}{sample.physical_value && <> → {sample.physical_value.display}{sample.physical_value.unit != null ? ` ${sample.physical_value.unit}` : ''}</>}</li>)}</ul></> : <p>Not decoded: {result.decode.kind}{result.decode.reason ? ` · ${result.decode.reason}` : ''}</p>}
    </div>}
  </section>;
}
