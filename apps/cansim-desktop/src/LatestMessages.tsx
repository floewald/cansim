// Presentation only. These counts come from the complete application journal,
// not the trace pages currently loaded by this window.
export interface LatestMessage {
  endpoint: string; identifier: string; identifierFormat: string; form: string;
  dlc: number; requestedDlc: number | null; bitRateSwitch: boolean | null;
  errorStateIndicator: string | null; payload: number[]; hasPayload: boolean;
  observedCount: string; latestSequence: string; observedAtNanos: string; ageNanos: string;
  capturePoint: string; provenance: string; causedByTx: string | null;
}
export interface LatestMessageSnapshot {
  referenceNanos: string; journalHead: string | null;
  totalObservations: string; omittedObservations: string; rows: LatestMessage[];
}

function virtualMs(nanos: string): string {
  const value = BigInt(nanos);
  const fraction = (value % 1_000_000n).toString().padStart(6, "0").replace(/0+$/, "");
  return `${value / 1_000_000n}${fraction ? `.${fraction}` : ""} ms`;
}
function bytes(row: LatestMessage): string {
  return row.hasPayload ? `[${row.payload.map(value => value.toString(16).padStart(2, "0")).join(" ")}]`
    : `Remote request · DLC ${row.requestedDlc}`;
}

export function LatestMessages({ snapshot, selectedSequence, loadedSequences, onSelect }: {
  snapshot: LatestMessageSnapshot; selectedSequence: string | null;
  loadedSequences: ReadonlySet<string>; onSelect: (sequence: string) => void;
}) {
  const selected = snapshot.rows.find(row => row.latestSequence === selectedSequence);
  return <section className="card latest-messages" aria-label="Virtual latest messages">
    <h2>Latest messages</h2>
    <p className="subtitle">Completed virtual session · {snapshot.totalObservations} observed frames in the full journal.
      {" "}Reference: {virtualMs(snapshot.referenceNanos)} · ages use virtual time, not device health.</p>
    {snapshot.omittedObservations !== "0" && <p className="warning">{snapshot.omittedObservations} observations excluded by the row limit; not an omitted-message count.</p>}
    <div className="table-wrap latest-message-scroll" tabIndex={0} role="region" aria-label="Latest-message rows">
      <table><thead><tr><th>Bus endpoint</th><th>CAN identity</th><th>Latest payload / request</th><th>Observed count</th><th>Last virtual time</th><th>Virtual age</th><th>Raw reference</th></tr></thead>
        <tbody>{snapshot.rows.map(row => <tr key={`${row.endpoint}:${row.identifierFormat}:${row.identifier}:${row.form}`} className={selectedSequence === row.latestSequence ? "selected-row" : ""}>
          <td>{row.endpoint}</td><td><code>{row.identifier}</code> · {row.identifierFormat}<br/>{row.form} · DLC {row.dlc}
            {row.bitRateSwitch !== null && <><br/>BRS {row.bitRateSwitch ? "on" : "off"} · {row.errorStateIndicator}</>}</td>
          <td><code>{bytes(row)}</code></td><td>{row.observedCount}</td><td>{virtualMs(row.observedAtNanos)}</td><td>{virtualMs(row.ageNanos)}</td>
          <td><button className="trace-select" aria-label={`Select latest raw frame ${row.latestSequence}`} onClick={() => onSelect(row.latestSequence)}>#{row.latestSequence}</button>
            {!loadedSequences.has(row.latestSequence) && <small> · trace page not loaded</small>}</td>
        </tr>)}</tbody></table>
      {snapshot.rows.length === 0 && <p className="subtitle">No observed frames.</p>}
    </div>
    {selected && <p className="signal-source">Selected latest raw frame #{selected.latestSequence} · {selected.capturePoint} · {selected.provenance}
      {" "}· caused by TX {selected.causedByTx ?? "unknown"}. {loadedSequences.has(selected.latestSequence) ? "Linked to loaded trace/chart evidence." : "Shown from the full journal; its trace page is not loaded. No page was fetched."}</p>}
  </section>;
}
