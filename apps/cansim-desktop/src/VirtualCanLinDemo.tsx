import { useEffect, useRef, useState } from 'react';
import { invoke } from './desktopBridge';

type Base = {event_order: string; dispatch_order: string | null; at_ns: string; network_id: string; source_participant: string; source_port: string; sequence: string};
type CanEvent = Base & {protocol: 'can'; capture_point: string; endpoint: string; provenance: {kind: string; id: string}; caused_by_tx: string | null; frame: {identifier: number; identifier_format: string; frame_form: string; dlc: number; data: number[]; fd_flags: unknown | null}};
type LinHeader = Base & {protocol: 'lin'; kind: 'header'; identifier: number; protected_identifier: number; break: string; sync_byte: number};
type LinResponse = Base & {protocol: 'lin'; kind: 'response'; header_sequence: string; data: number[]; checksum: number};
type Event = CanEvent | LinHeader | LinResponse;
type Report = {profiles: {can: string; lin: string}; virtual_time_ns: string; motor: {target_ticks: number; position_ticks: number}; events: Event[]};
const hex = (value: number) => `0x${value.toString(16).toUpperCase().padStart(2,'0')}`;
const bytes = (value: number[]) => value.map(byte => byte.toString(16).padStart(2,'0')).join(' ');

export function VirtualCanLinDemo({onStatusChange}: {onStatusChange?: (status: string | null) => void}) {
  const [result,setResult] = useState<Report | null>(null), [busy,setBusy] = useState(false), [error,setError] = useState<string | null>(null);
  const pending = useRef(false), mounted = useRef(false);
  useEffect(() => {mounted.current = true; return () => {mounted.current = false;};}, []);
  useEffect(() => {onStatusChange?.(busy ? 'CAN and LIN example: running' : error ? `CAN and LIN example: ${error}` : null);}, [busy, error, onStatusChange]);
  async function run() {
    if (pending.current) return;
    pending.current = true; setBusy(true); setError(null); setResult(null);
    try {const report = await invoke<Report>('run_virtual_can_lin_demo', {}); if (mounted.current) setResult(report);}
    catch (reason) {if (mounted.current) setError(String(reason));}
    finally {pending.current = false; if (mounted.current) setBusy(false);}
  }
  return <section aria-label="Virtual CAN and LIN timeline">
    <h3>Virtual CAN and LIN timeline</h3>
    <p>One isolated virtual session runs a Classic CAN motor fixture and a LIN schedule for 50 ms on a shared clock. No automatic forwarding, LDF or ARXML binding, recording, physical timing or hardware is included. Motor model position is not physical feedback.</p>
    <button onClick={() => void run()} disabled={busy}>Run virtual CAN and LIN example</button>
    {busy && <p role="status">Running virtual CAN and LIN example…</p>}
    {error && <p role="alert" className="error">Virtual CAN and LIN example: {error}</p>}
    {result && <div aria-label="Virtual CAN and LIN result">
      <p>{result.profiles.can} · {result.profiles.lin} · shared virtual time {result.virtual_time_ns} ns · motor target {result.motor.target_ticks} ticks · model position {result.motor.position_ticks} ticks</p>
      <p>Report order shows how this run dispatched events, including events at the same virtual instant. CAN and LIN retain separate protocol-local sequence numbers; this list is not a combined recording.</p>
      <ol>{result.events.map(event => <li key={event.event_order} aria-label={`Mixed event ${event.event_order}`}>
        <strong>Report #{event.event_order}</strong> · {event.at_ns} ns · {event.protocol.toUpperCase()} local #{event.sequence} · {event.network_id} · {event.source_participant}/{event.source_port} · {event.dispatch_order == null ? 'before scheduled dispatch' : `dispatch #${event.dispatch_order}`}
        {event.protocol === 'can' ? <> · CAN {event.frame.identifier_format} {event.frame.frame_form} {hex(event.frame.identifier)} · DLC {event.frame.dlc} · bytes <code>{bytes(event.frame.data)}</code> · endpoint {event.endpoint} · {event.capture_point} · {event.provenance.kind} {event.provenance.id}{event.caused_by_tx != null ? ` · caused by transmission ${event.caused_by_tx}` : ''}{event.frame.fd_flags != null ? ` · FD flags ${JSON.stringify(event.frame.fd_flags)}` : ''}</>
          : event.kind === 'header' ? <> · LIN header · ID {hex(event.identifier)} · protected ID {hex(event.protected_identifier)} · {event.break} break · sync {hex(event.sync_byte)}</>
          : <> · LIN response to header #{event.header_sequence} · bytes <code>{bytes(event.data)}</code> · checksum {hex(event.checksum)}</>}
      </li>)}</ol>
    </div>}
  </section>;
}
