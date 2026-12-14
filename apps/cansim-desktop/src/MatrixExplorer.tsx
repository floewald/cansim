import { useEffect, useRef, useState } from 'react';
import { invoke } from './desktopBridge';

type NamedValue = { rawValue: number; label: string };
type Conversion = { offsetNumerator: string; factorNumerator: string; denominator: string; unit: string | null };
type Signal = { name: string; startBit: number; bitLength: number; encoding: string; rawMinimum: number; rawMaximum: number; namedValues: NamedValue[]; conversion: Conversion | null };
type Message = { name: string; identifier: number; payloadLength: number; frameForm: string; signals: Signal[] };
type Matrix = { profile: string; sourceDigest: string; channel: { name: string; path: string; messages: Message[] } };
type Selected = { message: number; signal: number };

const hex = (number: number) => `0x${number.toString(16).toUpperCase()}`;
const frameForm = (value: string) => value === 'fd_data' ? 'CAN FD data' : value === 'classic_data' ? 'Classic CAN data' : value;

/** Passive definition browsing has its own lifetime: it never changes the active run. */
export function MatrixExplorer({onStatusChange}: {onStatusChange?: (status: string | null) => void}) {
  const [matrix, setMatrix] = useState<Matrix | null>(null);
  const [sourceLabel, setSourceLabel] = useState('');
  const [query, setQuery] = useState('');
  const [rawQuery, setRawQuery] = useState('');
  const [selected, setSelected] = useState<Selected | null>(null);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const epoch = useRef(0);
  useEffect(() => () => { epoch.current++; }, []);
  useEffect(() => {onStatusChange?.(pending ? 'Matrix inspection: running' : error ? `Matrix inspection: ${error}` : null);}, [pending, error, onStatusChange]);

  async function load(file?: File, fdExample = false) {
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
      const next = await invoke<Matrix>(fdExample ? 'inspect_virtual_fd_example_matrix' : 'inspect_servo_arxml_matrix', fdExample ? {} : { source });
      if (current !== epoch.current) return;
      setMatrix(next); setSourceLabel(file ? file.name : fdExample ? 'Bundled CAN FD example' : 'Bundled servo example');
      setSelected(null); setQuery(''); setRawQuery('');
    } catch (reason) {
      if (current === epoch.current) setError(String(reason));
    } finally {
      if (current === epoch.current) setPending(false);
    }
  }

  const normalized = query.trim().toLowerCase();
  const rawText = rawQuery.trim();
  const rawNumber = /^\d+$/.test(rawText) ? Number(rawText) : NaN;
  const rawValid = !rawText || (Number.isSafeInteger(rawNumber) && rawNumber >= 0);
  const results = matrix?.channel.messages.flatMap((message, messageIndex) => {
    const messageMatch = !normalized || `${message.name} ${message.identifier} ${hex(message.identifier)}`.toLowerCase().includes(normalized);
    const signals = message.signals.map((signal, signalIndex) => ({signal, signalIndex})).filter(({signal}) => {
      const textMatch = messageMatch || signal.name.toLowerCase().includes(normalized) || signal.namedValues.some(value => value.label.toLowerCase().includes(normalized));
      const rawMatch = rawValid && (!rawText || signal.namedValues.some(value => value.rawValue === rawNumber));
      return textMatch && rawMatch;
    });
    return signals.length ? [{message, messageIndex, signals}] : [];
  }) ?? [];
  const message = selected ? matrix?.channel.messages[selected.message] : undefined;
  const signal = selected && message ? message.signals[selected.signal] : undefined;

  return <section className="matrix-explorer" aria-label="Matrix explorer">
    <header><h3>Matrix explorer</h3><p>Inspect message and signal definitions without starting a run. These are definitions, not observed trace values.</p></header>
    <div className="matrix-actions">
      <button onClick={() => void load()}>Open bundled servo matrix</button>
      <button onClick={() => void load(undefined, true)}>Open bundled CAN FD matrix</button>
      <label>Choose local .arxml <input aria-label="Choose local ARXML matrix" type="file" accept=".arxml" onChange={event => {
        const file = event.currentTarget.files?.[0]; event.currentTarget.value = ''; if (file) void load(file);
      }}/></label>
    </div>
    {pending && <p role="status">Inspecting matrix… The previous successful definition remains visible.</p>}
    {error && <p role="alert" className="error">Could not inspect this matrix: {error}. The previous successful definition remains available.</p>}
    {!matrix && <p>Choose the bundled example or a supported local file to explore it.</p>}
    <details><summary>Supported ARXML profile</summary><p>One CAN channel with Classic data frames or explicitly identified CAN FD data frames (1–8, 12, 16, 20, 24, 32, 48 or 64 bytes), up to 16 messages and 16 signals in a file up to 32,768 bytes. The importer supports bounded named raw values from in-document text tables. It supports a bounded linear conversion and optional unit. It rejects unsupported content, including non-wire payload lengths, LIN, other conversions, declared ranges, ECU ownership and cross-file references. Rejection does not mean the source has no such information.</p></details>
    {matrix && <>
      <p className="matrix-source"><strong>{sourceLabel}</strong> · {matrix.channel.name} <small>{matrix.channel.path}</small></p>
      <p className="signal-source">{matrix.profile} · source digest <code>{matrix.sourceDigest}</code> · not saved or connected to the active run</p>
      <div className="matrix-search"><label>Find a message, signal, label or CAN ID<input type="search" aria-label="Search names, labels and CAN IDs" value={query} placeholder="Name, label or CAN ID, e.g. 0x101" onChange={event => {setQuery(event.target.value); setSelected(null);}}/></label>
        <label>Find an exact named raw value<input type="text" inputMode="numeric" aria-label="Search named raw values" value={rawQuery} placeholder="Decimal raw value, e.g. 1" onChange={event => {setRawQuery(event.target.value); setSelected(null);}}/></label>
        <button onClick={() => {setQuery(''); setRawQuery(''); setSelected(null);}} disabled={!query && !rawQuery}>Clear search</button></div>
      {!rawValid && <p role="alert" className="error">Enter a whole decimal raw value.</p>}
      <div className="matrix-content">
        <div className="matrix-results" aria-label="Matrix search results">
          {results.length === 0 ? <p>No matching messages or signals.</p> : results.map(({message, messageIndex, signals}) => <section key={`${message.identifier}:${message.name}`}>
            <h4>{message.name} <small>{hex(message.identifier)} · {message.identifier} · {frameForm(message.frameForm)} · {message.payloadLength} bytes</small></h4>
            <ul>{signals.map(({signal, signalIndex}) => <li key={signal.name}><button aria-pressed={selected?.message === messageIndex && selected.signal === signalIndex} onClick={() => setSelected({message:messageIndex, signal:signalIndex})}>{signal.name}</button>{signal.namedValues.length > 0 && <small className="matrix-named-values">{signal.namedValues.map(value => `${value.rawValue}: ${value.label}`).join(' · ')}</small>}</li>)}</ul>
          </section>)}
        </div>
        <aside className="matrix-detail" aria-label="Selected signal definition">
          {signal && message ? <><h4>{signal.name}</h4><dl>
            <div><dt>Message</dt><dd>{message.name} · {hex(message.identifier)} ({message.identifier}) · {frameForm(message.frameForm)} · {message.payloadLength} bytes</dd></div>
            <div><dt>Channel</dt><dd>{matrix.channel.path}</dd></div>
            <div><dt>Frame bit position / length</dt><dd>{signal.startBit} / {signal.bitLength} bits</dd></div>
            <div><dt>Encoding</dt><dd>{signal.encoding === 'unsigned-little-endian' ? 'Unsigned, little-endian' : signal.encoding}</dd></div>
            <div><dt>Representable raw range</dt><dd>{signal.rawMinimum}–{signal.rawMaximum} <small>(encoding limits, not an imported valid range)</small></dd></div>
            <div><dt>Linear conversion</dt><dd>{signal.conversion ? `(${signal.conversion.offsetNumerator} + ${signal.conversion.factorNumerator} × raw) / ${signal.conversion.denominator}` : 'No linear conversion is defined for this signal in the supported source.'}</dd></div>
            {signal.conversion && <div><dt>Unit</dt><dd>{signal.conversion.unit ?? 'Not defined'}</dd></div>}
          </dl><h5>Named raw values</h5>{signal.namedValues.length ? <><ul>{signal.namedValues.map(value => <li key={value.rawValue}>{value.rawValue}: {value.label}</li>)}</ul><p>Unlisted raw values are not automatically invalid.</p></> : <p>No named value table is defined for this signal in the supported source.</p>}
          <p>Declared valid range and ECU ownership are unavailable in this profile. Named raw values and conversions describe definitions, not observed values.</p></> : <p>Select a signal to inspect its definition.</p>}
        </aside>
      </div>
    </>}
  </section>;
}
