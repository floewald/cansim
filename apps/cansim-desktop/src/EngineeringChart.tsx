import { useEffect, useId, useRef, useState } from "react";
import { bindChartGestures } from "./chartGestures";
import { buildLane, type ChartSeries } from "./chartModel";
import { chartEndMs, chartWindow, initialChartViewport, panChart, pauseChart, zoomChart, type ChartViewportState } from "./chartViewport";

interface Props { series: ChartSeries[]; selectedSequence: string | null; onSelect: (sequence: string) => void; sourceLabel: string; timeLabel?: string; legendLabel?: string; sampleTimeContext?: string; defaultFollowing?: boolean; compactLegend?: boolean; overlaySharedScale?: boolean; }
export function EngineeringChart({ series, selectedSequence, onSelect, sourceLabel, timeLabel = "Time (ms)", legendLabel = "Last loaded · historical", sampleTimeContext = "", defaultFollowing = false, compactLegend = false, overlaySharedScale = false }: Props) {
  const [visibility, setVisibility] = useState<Record<string, boolean>>({});
  const [viewport, setViewport] = useState<ChartViewportState>(() => initialChartViewport(defaultFollowing));
  // Multiple continuity charts can share one window. Their clip IDs must not.
  const clipId = useId();
  const visible = (signal: ChartSeries) => visibility[signal.id] ?? signal.defaultVisible ?? true;
  const shown = series.filter(visible);
  // Overlay only genuinely compatible scales, even when a conflicting series
  // is currently hidden; otherwise its return could silently change meaning.
  const first = series[0];
  const overlay = !!overlaySharedScale && !!first && Number.isFinite(first.minimum) && Number.isFinite(first.maximum)
    && first.maximum > first.minimum && series.every(signal => signal.unit === first.unit && signal.minimum === first.minimum && signal.maximum === first.maximum);
  const laneCount = overlay && shown.length ? 1 : shown.length;
  const latest = chartEndMs(series);
  const window = chartWindow(viewport, latest);
  // Virtual panes are narrower than the full analysis view; keep labels
  // readable while allowing the complete time range to fit beside the panel.
  const width = compactLegend ? 500 : 840;
  // Read current view data without reattaching listeners on every received
  // sample or pan update; reattachment would cancel an in-progress drag.
  const gestureState = useRef({ viewport, latest });
  gestureState.current = { viewport, latest };
  const [plot, setPlot] = useState<SVGSVGElement | null>(null);
  const [filter, setFilter] = useState("");
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
  // Catalog search/collapse changes the list only. Checkbox visibility is the
  // deliberate plot action; filtering must not silently remove observations.
  const catalog = series.filter(signal => `${signal.group ?? "Signals"} ${signal.label}`.toLowerCase().includes(filter.toLowerCase()));
  const groups = [...new Set(catalog.map(signal => signal.group ?? "Signals"))];
  useEffect(() => {
    if (!plot) return;
    return bindChartGestures(plot, {
      width, lanes: laneCount, read: () => gestureState.current,
      onPan: (origin, fraction) => setViewport(panChart(origin.viewport, origin.latest, fraction)),
      onZoom: (factor, anchor) => setViewport(current => zoomChart(current, gestureState.current.latest, factor, anchor)),
    });
  }, [plot, laneCount, width]);
  const ticks = Array.from({ length: 6 }, (_, index) => window.startMs + (window.endMs - window.startMs) * index / 5);
  const x = (time: number) => 56 + (time - window.startMs) / (window.endMs - window.startMs) * (width - 70);
  const cursor = series.flatMap(signal => signal.samples).find(sample => sample.rawSequence === selectedSequence && Number.isFinite(sample.timeMs) && sample.timeMs >= window.startMs && sample.timeMs <= window.endMs);
  const follow = () => setViewport(current => ({ ...current, mode: "follow", frozen: null }));
  const fit = () => setViewport(current => ({ ...current, mode: "fit", frozen: null }));
  const pan = (fraction: number) => setViewport(current => panChart(current, latest, fraction));
  const zoom = (factor: number) => setViewport(current => zoomChart(current, latest, factor));
  const legend = <aside className="chart-legend" aria-label="Signal legend" tabIndex={0}>
      <h3>Signals</h3><input type="search" aria-label="Find signals" placeholder="Find signal…" value={filter} onChange={event => setFilter(event.target.value)}/>
      <p>{legendLabel}</p>
      <table className="chart-signal-table" aria-label="Signal visibility"><thead><tr><th>Show</th><th>Signal</th><th>Last</th></tr></thead>
        {groups.map(group => <tbody key={group}><tr className="chart-signal-group"><th colSpan={3}><button aria-expanded={!collapsed[group]} onClick={() => setCollapsed(current => ({ ...current, [group]: !current[group] }))}>{collapsed[group] ? "▸" : "▾"} {group}</button></th></tr>
          {!collapsed[group] && catalog.filter(signal => (signal.group ?? "Signals") === group).map(signal => <tr key={signal.id}>
            <td><input id={`${clipId}-signal-${series.indexOf(signal)}`} type="checkbox" aria-label={`Show ${signal.label}`} checked={visible(signal)} onChange={event => setVisibility(current => ({ ...current, [signal.id]: event.target.checked }))}/></td>
            <td><label htmlFor={`${clipId}-signal-${series.indexOf(signal)}`}><span className="chart-signal-name" style={{ color: signal.colour }}>{signal.label}</span><small>{signal.unit || "raw"}</small></label></td>
            <td>{signal.samples.at(-1)?.value ?? "—"}</td>
          </tr>)}
        </tbody>)}
      </table>{catalog.length === 0 && <p>No matching signals. Plotted visibility is unchanged.</p>}
    </aside>;
  const followControl = viewport.mode === "follow" ? <button onClick={() => setViewport(current => pauseChart(current, latest))}>Pause following</button>
    : <button onClick={follow}>{viewport.mode === "paused" ? "Resume following" : "Follow latest"}</button>;
  const viewState = <span>{viewport.mode === "paused" ? "View paused" : viewport.mode === "follow" ? "Following samples" : "Loaded history"}</span>;
  const timeWindow = <><button onClick={fit}>Fit history</button>
    <label>Time window<select aria-label="Chart time window duration" value={viewport.windowMs} disabled={viewport.mode === "paused"}
      onChange={event => { const windowMs = Number(event.target.value); if ([1000, 5000, 10000, 30000].includes(windowMs)) setViewport(current => ({ ...current, windowMs })); }}>
      {[1000, 5000, 10000, 30000].map(duration => <option key={duration} value={duration}>{duration / 1000} s</option>)}
    </select></label></>;
  const timeNavigation = <div className="chart-controls" role="group" aria-label="Chart time navigation">
    <button onClick={() => pan(-0.25)} title="Pan one quarter-window earlier">Earlier</button>
    <button onClick={() => pan(0.25)} title="Pan one quarter-window later">Later</button>
    <button onClick={() => zoom(0.5)} aria-label="Zoom in" title="Zoom in (+)"><svg viewBox="0 0 24 24" className="chart-tool-icon" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0ZM15 15l6 6M6 10h8m-4-4v8"/></svg></button>
    <button onClick={() => zoom(2)} aria-label="Zoom out" title="Zoom out (−)"><svg viewBox="0 0 24 24" className="chart-tool-icon" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0ZM15 15l6 6M6 10h8"/></svg></button>
    <button onClick={() => setViewport(initialChartViewport(defaultFollowing))}>Reset time</button>
  </div>;
  return <div className={compactLegend ? "engineering-chart engineering-chart--compact" : "engineering-chart"}>
    {compactLegend ? <fieldset className="chart-side-signals" aria-label="Chart signals">
      <legend>Signals</legend><p>{legendLabel}</p>
      {series.map(signal => {
        const last = signal.samples.at(-1);
        const lastValid = last && Number.isFinite(last.value) && Number.isFinite(last.timeMs) && last.timeMs >= 0;
        return <div className="chart-side-signal" key={signal.id}>
          <label><input type="checkbox" aria-label={`Show ${signal.label}`} checked={visible(signal)} onChange={event => setVisibility(current => ({ ...current, [signal.id]: event.target.checked }))}/>
            <span className="chart-inline-signal-name" style={{color: signal.colour}}>{signal.label}</span></label>
          <small>{!last ? "No samples" : lastValid ? `${last.value} ${signal.unit || "raw"} · ${last.timeMs} ms · raw #${last.rawSequence}` : `Invalid latest sample · raw #${last.rawSequence}`}</small>
        </div>;
      })}
    </fieldset> : legend}
    <div className="engineering-plot">
      <p className="signal-source">{sourceLabel}</p>
      {compactLegend ? <>
        <div className="chart-compact-toolbar" role="group" aria-label="Chart view">
          <details className="chart-time-disclosure"><summary>Time navigation</summary>
            <div className="chart-time-options"><div className="chart-controls">{timeWindow}</div>{timeNavigation}</div>
          </details>
          {followControl}{viewState}
        </div>
      </> : <>
        <div className="chart-controls" role="group" aria-label="Chart time window">{followControl}{timeWindow}{viewState}</div>
        {timeNavigation}
      </>}
      {shown.length === 0 ? <p>Select a signal from the legend.</p> : <div className="chart-scroll" role="region" aria-label="Scrollable signal lanes" tabIndex={0} aria-describedby={`${clipId}-help`}><svg ref={setPlot} viewBox={`0 0 ${width} ${laneCount * 138 + 35}`} aria-label="Signal chart with received samples"
        tabIndex={0} role="group" aria-describedby={`${clipId}-help`} aria-keyshortcuts="ArrowLeft ArrowRight + - Home"
        onKeyDown={event => {
          // Marker keys belong to the selected evidence, not viewport motion;
          // modified shortcuts remain available to the browser/desktop host.
          if (event.target !== event.currentTarget || event.ctrlKey || event.metaKey || event.altKey) return;
          if (event.key === "ArrowLeft") pan(-0.25);
          else if (event.key === "ArrowRight") pan(0.25);
          else if (event.key === "+" || event.key === "=") zoom(0.5);
          else if (event.key === "-") zoom(2);
          else if (event.key === "Home") fit();
          else return;
          event.preventDefault();
        }}>
        <defs><clipPath id={clipId}><rect x="56" y="24" width={width - 70} height="86"/></clipPath></defs>
        {shown.map((signal, index) => {
          const lane = buildLane(signal, width, undefined, window);
          return <g key={signal.id} transform={`translate(0 ${overlay ? 0 : index * 138})`}>
            {(!overlay || index === 0) && <><text x="56" y="14" className="chart-label">{overlay ? `Value (${signal.unit || "raw"})` : `${signal.label} (${signal.unit || "raw"})`}</text>
            {[0, 1, 2].map(tick => <g key={tick}><line className="chart-grid" x1="56" x2={width - 14} y1={24 + tick * 43} y2={24 + tick * 43}/><text className="chart-axis" x="48" y={28 + tick * 43} textAnchor="end">{(signal.maximum - tick * (signal.maximum - signal.minimum) / 2).toFixed(1)}</text></g>)}
            {ticks.map(tick => <line key={tick} className="chart-grid" x1={x(tick)} x2={x(tick)} y1="24" y2="110"/>)}</>}
            <g clipPath={`url(#${clipId})`}>{lane.paths.map((path, pathIndex) => <path key={pathIndex} d={path} fill="none" stroke={signal.colour} strokeWidth="1.5" strokeDasharray="5 3"/>)}</g>
            {lane.points.map((point, pointIndex) => <circle key={`${point.rawSequence}:${pointIndex}`} data-raw-sequence={point.rawSequence} cx={point.x} cy={point.y} r={selectedSequence === point.rawSequence ? 5 : 3} fill={signal.colour} stroke={selectedSequence === point.rawSequence || point.outOfRange ? "var(--wb-text)" : "none"} role="button" tabIndex={0} aria-label={`${signal.label}, ${point.value} ${signal.unit}, ${point.timeMs} ms${sampleTimeContext ? ` ${sampleTimeContext}` : ""}, raw frame ${point.rawSequence}${point.evidenceLabel ? `, ${point.evidenceLabel}` : ""}`} onClick={() => onSelect(point.rawSequence)} onKeyDown={event => { if (event.key === "Enter" || event.key === " ") { event.preventDefault(); onSelect(point.rawSequence); } }}><title>{`${point.value} ${signal.unit} at ${point.timeMs} ms${sampleTimeContext ? ` ${sampleTimeContext}` : ""} · raw #${point.rawSequence}${point.evidenceLabel ? ` · ${point.evidenceLabel}` : ""}${point.outOfRange ? " · outside displayed scale" : ""}`}</title></circle>)}
            {cursor && (!overlay || index === 0) && <line className="chart-cursor" x1={x(cursor.timeMs)} x2={x(cursor.timeMs)} y1="24" y2="110"/>}
            {!overlay && lane.rejected > 0 && <text x="56" y="130" className="chart-label">{lane.rejected} invalid observations omitted; connectors broken.</text>}
          </g>;
        })}
        {ticks.map(tick => <text key={tick} className="chart-axis" x={x(tick)} y={laneCount * 138 + 4} textAnchor="middle">{Number(tick.toFixed(3))}</text>)}
        <text className="chart-label" x={width / 2} y={laneCount * 138 + 26} textAnchor="middle">{timeLabel}</text>
      </svg></div>}
      {overlay && shown.map(signal => { const count = buildLane(signal, width, undefined, window).rejected; return count > 0 && <p key={signal.id} className="warning">{signal.label}: {count} invalid observations omitted; connectors broken.</p>; })}
      <footer className="chart-footer"><span>● observed sample · ┄ display assumption</span>
        <details className="chart-help" id={`${clipId}-help`}><summary aria-label="Chart help" title="Chart help">?</summary>
          <div><p>Markers are received observations; dashed connectors are step/linear display assumptions, not continuous measurements.</p>
            <p>Focus the plot to navigate. Arrow keys: earlier/later by a quarter-window. +/−: midpoint time zoom. Home: fit loaded history.
              Manual navigation pauses following; Resume following catches up. Reset time restores this chart’s initial view.</p>
            <p>Drag a lane background to pan time after zooming in; at Fit history there may be no room to pan.
              Starting on a marker selects evidence instead. Wheel inside a lane zooms around the pointer.
              Modified gestures and touch remain with the browser.</p>
            <p>For more lanes, use the scrollbars or focus the scroll area and press PageUp/PageDown. The time axis is below the last lane.
              On charts with a signal catalog, search/collapse filters the list only; checkboxes control plotted visibility.
              Marker click or Enter/Space selects its raw frame. Value-axis editing is not enabled yet.</p>
            <p>Pausing the view does not stop reception or recording. No new sample means no automatic time advance.</p>
          </div>
        </details>
      </footer>
    </div>
  </div>;
}
