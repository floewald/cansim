// Display only: grouping and retained-cache counts belong to the application.
export interface PhysicalLatestMessage {
  adapter: string; channel: string; boot: string; configuration: string;
  identifier: string; identifierFormat: string; form: string; capturePoint: string;
  dlc: number; requestedDlc: number | null; bitRateSwitch: boolean | null;
  errorStateIndicator: string | null; payload: number[]; hasPayload: boolean;
  retainedObservedCount: string; rawSequence: string; deviceTimeUs: string;
  hostReceivedAtUs: string; timestampProvenance: string;
}
export interface PhysicalLatestMessageSnapshot {
  feedId: string; sourceLabel: string; retainedFacts: string;
  retainedObservations: string; excludedObservations: string; evictedFacts: string;
  rows: PhysicalLatestMessage[];
}

function identity(row: PhysicalLatestMessage): string {
  return [row.adapter, row.channel, row.boot, row.configuration,
    row.identifierFormat, row.identifier, row.form, row.capturePoint].join(":");
}
function compare(a: PhysicalLatestMessage, b: PhysicalLatestMessage): number {
  const left = BigInt(a.identifier), right = BigInt(b.identifier);
  // Stable identity order prevents cyclic messages from swapping rows on every
  // reception. This changes presentation order, not the underlying evidence.
  return left < right ? -1 : left > right ? 1 : identity(a).localeCompare(identity(b));
}

export function PhysicalLatestMessages({ snapshot, selectedSequence, loadedSequences, onSelect, interrupted, exhausted }: {
  snapshot: PhysicalLatestMessageSnapshot; selectedSequence: string | null;
  loadedSequences: ReadonlySet<string>; onSelect: (sequence: string) => void;
  interrupted: boolean; exhausted: boolean;
}) {
  const rows = [...snapshot.rows].sort(compare);
  const selected = rows.find(row => row.rawSequence === selectedSequence);
  return <section className="card latest-messages" aria-label="Physical latest messages">
    <h2>Latest CAN messages</h2>
    <p className="subtitle">{snapshot.sourceLabel} · {snapshot.retainedObservations} observations in the retained cache.
      {" "}One row per scoped CAN identity; counts are not complete bus totals.</p>
    {interrupted && <p className="warning">Observation interrupted — these rows are historical evidence.</p>}
    {exhausted && <p className="warning">Intake limit reached — later frames are unavailable.</p>}
    {snapshot.excludedObservations !== "0" && <p>{snapshot.excludedObservations} observations excluded by the row limit, not a unique-message count.</p>}
    {snapshot.evictedFacts !== "0" && <p>{snapshot.evictedFacts} display facts evicted, not a CAN-loss count.</p>}
    <div className="table-wrap latest-message-scroll" tabIndex={0} role="region" aria-label="Physical message rows">
      <table><thead><tr><th>CAN identity</th><th>Capture / scope</th><th>Latest payload / request</th><th>Retained count</th><th>Last device time</th><th>Raw reference</th></tr></thead>
        <tbody>{rows.map(row => <tr key={`${snapshot.feedId}:${identity(row)}`} data-message-id={row.identifier} className={selectedSequence === row.rawSequence ? "selected-row" : ""}>
          <td><code>{row.identifier}</code> · {row.identifierFormat}<br/>{row.form} · DLC {row.dlc}
            {row.bitRateSwitch !== null && <><br/>BRS {row.bitRateSwitch ? "on" : "off"} · {row.errorStateIndicator}</>}</td>
          <td>{row.capturePoint}<br/>adapter {row.adapter} / channel {row.channel}<br/>boot {row.boot} / config {row.configuration}</td>
          <td><code>{row.hasPayload ? `[${row.payload.map(value => value.toString(16).padStart(2, "0")).join(" ")}]` : `Remote request · DLC ${row.requestedDlc}`}</code></td>
          <td>{row.retainedObservedCount}</td><td>{row.deviceTimeUs} µs</td>
          <td><button className="trace-select" aria-label={`Select physical raw frame ${row.rawSequence}`} onClick={() => onSelect(row.rawSequence)}>#{row.rawSequence}</button>
            {!loadedSequences.has(row.rawSequence) && <small> · trace page not loaded</small>}</td>
        </tr>)}</tbody></table>
      {rows.length === 0 && <p className="subtitle">No observed CAN messages.</p>}
    </div>
    {selected && <p className="signal-source">Selected raw frame #{selected.rawSequence} · device {selected.deviceTimeUs} µs ({selected.timestampProvenance})
      {" "}· host receipt {selected.hostReceivedAtUs} µs in this connection's host clock.
      {" "}{loadedSequences.has(selected.rawSequence) ? "Linked to loaded trace/chart evidence." : "Trace page not loaded; no page was fetched."}</p>}
    <p className="signal-source">Feed {snapshot.feedId} · {snapshot.retainedFacts} retained facts. Latest retained observations do not establish device health or control authority.</p>
  </section>;
}
