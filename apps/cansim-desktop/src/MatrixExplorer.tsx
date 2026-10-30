import { useEffect, useRef, useState } from 'react';
import { invoke } from './desktopBridge';

type Signal = { name: string; startBit: number; bitLength: number; encoding: string; rawMinimum: number; rawMaximum: number };
type Message = { name: string; identifier: number; payloadLength: number; signals: Signal[] };
type Matrix = { profile: string; sourceDigest: string; channel: { name: string; path: string; messages: Message[] } };
type Selected = { message: number; signal: number };

const hex = (number: number) => `0x${number.toString(16).toUpperCase()}`;

/** Passive definition browsing has its own lifetime: it never changes the active run. */
export function MatrixExplorer() {
  const [matrix, setMatrix] = useState<Matrix | null>(null);
  const [sourceLabel, setSourceLabel] = useState('');
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState<Selected | null>(null);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const epoch = useRef(0);
  useEffect(() => () => { epoch.current++; }, []);

  async function load(file?: File) {
    // A later user selection wins even if an earlier file read or parse resolves last.
    const current = ++epoch.current;
    setPending(true); setError(null);
    try {
      let source: string | null = null;
      if (file) {
        if (file.size > 32768) throw new Error('ARXML source exceeds 32768 bytes');
        // Keep a UTF-8 BOM in the source: the digest identifies the actual selected bytes.
        source = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(await file.arrayBuffer());
      }
      if (current !== epoch.current) return;
      const next = await invoke<Matrix>('inspect_servo_arxml_matrix', { source });
      if (current !== epoch.current) return;
      setMatrix(next); setSourceLabel(file ? file.name : 'Bundled servo example');
      setSelected(null); setQuery('');
    } catch (reason) {
      if (current === epoch.current) setError(String(reason));
    } finally {
      if (current === epoch.current) setPending(false);
    }
  }

  const normalized = query.trim().toLowerCase();
  const results = matrix?.channel.messages.flatMap((message, messageIndex) => {
    const messageMatch = !normalized || `${message.name} ${message.identifier} ${hex(message.identifier)}`.toLowerCase().includes(normalized);
    const signals = message.signals.map((signal, signalIndex) => ({signal, signalIndex})).filter(({signal}) => messageMatch || signal.name.toLowerCase().includes(normalized));
    return signals.length ? [{message, messageIndex, signals}] : [];
  }) ?? [];
  const message = selected ? matrix?.channel.messages[selected.message] : undefined;
  const signal = selected && message ? message.signals[selected.signal] : undefined;

  return <section className="matrix-explorer" aria-label="Matrix explorer">
    <header><h3>Matrix explorer</h3><p>Inspect message and signal definitions without starting a run. These are definitions, not observed trace values.</p></header>
    <div className="matrix-actions">
      <button onClick={() => void load()}>Open bundled servo matrix</button>
      <label>Choose local .arxml <input aria-label="Choose local ARXML matrix" type="file" accept=".arxml" onChange={event => {
        const file = event.currentTarget.files?.[0]; event.currentTarget.value = ''; if (file) void load(file);
      }}/></label>
    </div>
    {pending && <p role="status">Inspecting matrix… The previous successful definition remains visible.</p>}
    {error && <p role="alert" className="error">Could not inspect this matrix: {error}. The previous successful definition remains available.</p>}
    {!matrix && <p>Choose the bundled example or a supported local file to explore it.</p>}
    <details><summary>Supported ARXML profile</summary><p>One Classic CAN channel, up to 16 messages and 16 signals in a file up to 32,768 bytes. This initial importer rejects unsupported content, including CAN FD, LIN, units, scaling, named values, declared ranges, ECU ownership and cross-file references. Rejection does not mean the source has no such information.</p></details>
    {matrix && <>
      <p className="matrix-source"><strong>{sourceLabel}</strong> · {matrix.channel.name} <small>{matrix.channel.path}</small></p>
      <p className="signal-source">{matrix.profile} · source digest <code>{matrix.sourceDigest}</code> · not saved or connected to the active run</p>
      <div className="matrix-search"><label>Find a message, signal or CAN ID<input type="search" aria-label="Search messages and signals" value={query} placeholder="Name or CAN ID, e.g. 0x101" onChange={event => setQuery(event.target.value)}/></label><button onClick={() => setQuery('')} disabled={!query}>Clear search</button></div>
      <div className="matrix-content">
        <div className="matrix-results" aria-label="Matrix search results">
          {results.length === 0 ? <p>No matching messages or signals.</p> : results.map(({message, messageIndex, signals}) => <section key={`${message.identifier}:${message.name}`}>
            <h4>{message.name} <small>{hex(message.identifier)} · {message.identifier} · {message.payloadLength} bytes</small></h4>
            <ul>{signals.map(({signal, signalIndex}) => <li key={signal.name}><button aria-pressed={selected?.message === messageIndex && selected.signal === signalIndex} onClick={() => setSelected({message:messageIndex, signal:signalIndex})}>{signal.name}</button></li>)}</ul>
          </section>)}
        </div>
        <aside className="matrix-detail" aria-label="Selected signal definition">
          {signal && message ? <><h4>{signal.name}</h4><dl>
            <div><dt>Message</dt><dd>{message.name} · {hex(message.identifier)} ({message.identifier}) · {message.payloadLength} bytes</dd></div>
            <div><dt>Channel</dt><dd>{matrix.channel.path}</dd></div>
            <div><dt>Frame bit position / length</dt><dd>{signal.startBit} / {signal.bitLength} bits</dd></div>
            <div><dt>Encoding</dt><dd>{signal.encoding === 'unsigned-little-endian' ? 'Unsigned, little-endian' : signal.encoding}</dd></div>
            <div><dt>Representable raw range</dt><dd>{signal.rawMinimum}–{signal.rawMaximum} <small>(encoding limits, not an imported valid range)</small></dd></div>
          </dl><p>Unit, scaling, named values, valid range and ECU ownership are unavailable in this profile.</p></> : <p>Select a signal to inspect its definition.</p>}
        </aside>
      </div>
    </>}
  </section>;
}
