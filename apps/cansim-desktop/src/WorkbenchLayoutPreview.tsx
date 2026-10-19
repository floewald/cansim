import { useState, type ReactNode } from "react";
import { EngineeringChart } from "./EngineeringChart";
import { hexPayload, previewFrames, previewMessages, previewSeries } from "./layoutPreviewData";

function Icon({ kind }: { kind: "hardware" | "bench" | "operate" | "settings" }) {
  const paths = {
    hardware: <><rect x="6" y="5" width="12" height="14" rx="1"/><path d="M9 1v4m6-4v4M9 19v4m6-4v4M1 9h5m-5 6h5m12-6h5m-5 6h5"/></>,
    bench: <><rect x="9" y="2" width="6" height="6"/><rect x="2" y="16" width="6" height="6"/><rect x="16" y="16" width="6" height="6"/><path d="M12 8v4H5v4m7-4h7v4"/></>,
    operate: <><path d="M3 20V4h18v16H3m4-5 4-7 4 8 3-5"/></>,
    settings: <><path d="M2 6h20M2 12h20M2 18h20"/><path d="M7 3v6m10 0v6M9 15v6"/></>,
  };
  return <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.4" aria-hidden="true">{paths[kind]}</svg>;
}
function Pane({ title, subtitle, children, className = "", hidden = false }: {
  title: string; subtitle: string; children: ReactNode; className?: string; hidden?: boolean;
}) {
  return <section className={`lp-pane ${className}`} aria-label={title} hidden={hidden}>
    <header className="lp-pane-heading"><h2>{title}</h2><span>{subtitle}</span>
      <button type="button" className="lp-detach" disabled title="Detached OS windows are a later implementation slice" aria-label={`Detach ${title}`}>↗</button>
    </header>{children}
  </section>;
}

// This separate entry owns only disposable view state. In particular, the
// target draft cannot become a command, even when embedded in a native host.
export function WorkbenchLayoutPreview() {
  const [appearance, setAppearance] = useState("light");
  const [view, setView] = useState("operate");
  const [layout, setLayout] = useState("chart");
  const [charts, setCharts] = useState(true);
  const [messages, setMessages] = useState(true);
  const [motor, setMotor] = useState(true);
  const [filter, setFilter] = useState("");
  const [selected, setSelected] = useState<string | null>("49");
  const [draft, setDraft] = useState("725");
  const frame = previewFrames.find(item => item.sequence === selected);
  const filtered = previewMessages.filter(row => `${row.id} ${row.name}`.toLowerCase().includes(filter.toLowerCase()));
  return <div className="layout-preview" data-theme={appearance}>
    <header className="lp-titlebar">
      <span className="lp-brand">cansim<span className="lp-brand-dot">.</span></span>
      <details className="lp-view-menu" onKeyDown={event => { if (event.key === "Escape") { event.currentTarget.open = false; event.currentTarget.querySelector("summary")?.focus(); } }}>
        <summary>View</summary><div className="lp-view-options">
          <strong>Workspace panes</strong>
          <label><input type="checkbox" checked={charts} onChange={event => setCharts(event.target.checked)}/>Signal chart</label>
          <label><input type="checkbox" checked={messages} onChange={event => setMessages(event.target.checked)}/>Latest messages</label>
          <label><input type="checkbox" aria-label="Show motor example" checked={motor} onChange={event => setMotor(event.target.checked)}/>Motor example</label>
          <button onClick={() => { setCharts(true); setMessages(true); setMotor(true); setLayout("chart"); }}>Restore layout</button>
          <small>Visibility only. Detachment is not implemented in this proposal.</small>
        </div>
      </details>
      <span className="lp-project">Motor example <span>/</span> workbench layout</span>
      <span className="lp-preview-label">OFFLINE DESIGN PREVIEW</span>
    </header>
    <div className="lp-body">
      <nav className="lp-activity" aria-label="Preview views">
        {(["hardware", "bench", "operate"] as const).map(id => <button key={id} aria-pressed={view === id} onClick={() => setView(id)}><Icon kind={id}/><span>{id === "operate" ? "Workbench" : id === "hardware" ? "Hardware" : "Bench"}</span></button>)}
        <button className="lp-settings" aria-pressed={view === "settings"} onClick={() => setView("settings")}><Icon kind="settings"/><span>Settings</span></button>
      </nav>
      <div className="lp-document">
        <div className="lp-toolbar">
          <div className="lp-source"><small>DATA SOURCE</small><strong>Example CAN 1</strong><span>Synthetic snapshot · Classic CAN</span></div>
          <div className="lp-command-group"><button className="lp-command-start" disabled aria-label="Start measurement">▷ Start</button><button disabled aria-label="Stop measurement">□ Stop</button></div>
          <div className="lp-command-group"><button disabled aria-label="Start recording"><span className="lp-record-dot"/>Record</button><span className="lp-toolbar-note">Recording unavailable<br/>No file is being written</span></div>
          <div className="lp-layout"><label>Pane order<select aria-label="Pane order" value={layout} onChange={event => setLayout(event.target.value)}><option value="chart">Chart above</option><option value="messages">Messages above</option></select></label></div>
        </div>
        <div className="lp-source-strip"><span><strong>Preview only</strong> · no connected device</span><span>Example clock: 0–12 s</span><span>Physical control unavailable</span></div>
        <main className="lp-workspace" hidden={view !== "operate"}>
          <div className="lp-main-column" data-layout={layout}>
            <Pane title="Signal chart" subtitle="Example CAN 1 · motor-target-v1" className="lp-chart-pane" hidden={!charts}>
              <div className="lp-chart-content"><EngineeringChart series={previewSeries} selectedSequence={selected} onSelect={setSelected}
                sourceLabel="Example CAN 1 · synthetic snapshot" timeLabel="Example time / ms" legendLabel="Last sample · 12.000 s"/>
                <div className="lp-chart-key"><span>● received sample (synthetic)</span><span>┄ step-hold assumption</span><span>Drag to pan · wheel to zoom · click to inspect</span></div>
              </div>
            </Pane>
            <Pane title="Latest messages" subtitle="Example CAN 1 · one row per CAN identity" className="lp-messages-pane" hidden={!messages}>
              <div className="lp-message-tools"><input aria-label="Filter latest messages" placeholder="Filter name or CAN ID…" value={filter} onChange={event => setFilter(event.target.value)}/><span>Snapshot at 12.000 s · not live health</span></div>
              <div className="lp-table-scroll"><table><thead><tr><th>CAN ID</th><th>Configured name</th><th>Dir.</th><th>Count</th><th>Interval</th><th>Age</th><th>Latest payload / hex</th></tr></thead>
                <tbody>{filtered.map(row => <tr key={`example:1:standard:${row.id}:classic-data`} data-message-id={row.id} className={selected === row.sequence ? "selected-row" : ""}>
                  <td><button className="lp-row-select" aria-label={`Inspect ${row.name}`} onClick={() => setSelected(row.sequence)}>{row.id}</button></td><td>{row.name}</td><td>RX</td><td>{row.count}</td><td>{row.periodMs} ms</td><td>0 ms</td><td><code>{hexPayload(row.payload)}</code></td>
                </tr>)}</tbody></table>{filtered.length === 0 && <p className="lp-empty">No messages match “{filter}”.</p>}</div>
              <div className="lp-pane-footnote">Standard 11-bit · Classic data · names from example definitions, not inferred ECU identity</div>
            </Pane>
            {!charts && !messages && <div className="lp-empty">Observation panes hidden. Restore them in View.</div>}
          </div>
          <aside className="lp-side-column">
            <Pane title="Motor example" subtitle="Example panel" hidden={!motor}>
              <div className="lp-panel-content">
                <p className="lp-eyebrow">LAST OBSERVATION / 12.000 s</p>
                <div className="lp-position">425 <span>ticks</span></div>
                <div className="lp-observed"><span>Observed target <b>375 ticks</b></span><span>Reported motion <b>Moving</b></span></div>
                <label className="lp-target">Target draft / 0–1000 ticks<input type="range" aria-label="Target draft slider" min="0" max="1000" value={draft} onChange={event => setDraft(event.target.value)}/></label>
                <div className="lp-target-row"><input type="number" aria-label="Target draft" min="0" max="1000" value={draft} onChange={event => setDraft(event.target.value)}/><button disabled aria-label="Apply target">Apply target</button></div>
                <div className="lp-permission"><span>Control permission</span><strong>Unavailable offline</strong></div>
                <div className="lp-arm-row"><button disabled aria-label="Arm">Arm</button><button disabled aria-label="Disarm">Disarm</button></div>
                <p className="lp-small">Draft editing only. No command submitted. Controller outcome and observed ECU response will be shown separately.</p>
              </div>
            </Pane>
            <Pane title="Frame inspector" subtitle="Linked selection">
              <div className="lp-panel-content" aria-live="polite">
                {frame ? <><div className="lp-inspector-title"><strong>{frame.id}</strong><span data-testid="inspector-sequence">{`#${frame.sequence}`}</span></div>
                  <dl className="lp-facts"><dt>Source</dt><dd>Example CAN 1</dd><dt>Time</dt><dd>{(frame.timeMs / 1000).toFixed(3)} s / synthetic</dd><dt>Identity</dt><dd>Standard 11-bit · Classic data</dd><dt>Payload</dt><dd>{frame.payload.length} bytes</dd></dl>
                  <code className="lp-byte-strip">{hexPayload(frame.payload)}</code>
                  {frame.actual !== undefined ? <dl className="lp-facts"><dt>Actual position</dt><dd>{frame.actual} ticks</dd><dt>Target position</dt><dd>{frame.target} ticks</dd></dl> : <p className="lp-small">Heartbeat counter: {frame.payload[1]}</p>}
                  <p className="lp-small">Synthetic example bytes, not firmware evidence. Chart markers link to the same snapshot.</p></> : <p>Select a chart marker or message ID.</p>}
              </div>
            </Pane>
          </aside>
        </main>
        <section className="lp-placeholder" aria-label="Preview settings" hidden={view !== "settings"}>
          <p className="lp-eyebrow">APPLICATION SETTINGS / PREVIEW ONLY</p>
          <h1>Settings</h1>
          <label className="lp-appearance-setting">Appearance<select aria-label="Appearance" value={appearance} onChange={event => setAppearance(event.target.value)}><option value="light">Light</option><option value="dark">Dark</option></select></label>
          <p>Changes apply to this preview only and are not saved between reloads. Signal settings, saved layouts and recording destinations remain separate implementation work.</p>
          <button aria-label="Back to workbench" onClick={() => setView("operate")}>Back to workbench</button>
        </section>
        <section className="lp-placeholder" hidden={view !== "hardware" && view !== "bench"}>
          <p className="lp-eyebrow">DESIGN BOUNDARY / NO CONFIGURATION APPLIED</p>
          <h1>{view === "hardware" ? "Hardware connections" : "Logical bench"}</h1>
          <p>{view === "hardware" ? "Adapters, endpoints, channels and bitrates belong here. This proposal does not enumerate or open devices."
            : "Buses, ECU definitions and simulation models belong here, separate from their hardware bindings."}</p>
          <button onClick={() => setView("operate")}>Back to workbench</button>
        </section>
        <footer className="lp-status"><span>Design review · synthetic data · no hardware access</span><span>Chart / messages / panel → future independent dockable panes</span></footer>
      </div>
    </div>
  </div>;
}
