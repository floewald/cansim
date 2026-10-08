import { useState } from "react";
import { buildLane, type ChartSeries } from "./chartModel";

interface Props { series: ChartSeries[]; selectedSequence: string | null; onSelect: (sequence: string) => void; sourceLabel: string; timeLabel?: string; legendLabel?: string; }
export function EngineeringChart({ series, selectedSequence, onSelect, sourceLabel, timeLabel = "Time (ms)", legendLabel = "Last loaded · historical" }: Props) {
  const [visibility, setVisibility] = useState<Record<string, boolean>>({});
  const visible = (signal: ChartSeries) => visibility[signal.id] ?? signal.defaultVisible ?? true;
  const shown = series.filter(visible);
  const end = Math.max(1, ...series.flatMap(signal => signal.samples.map(sample => Number.isFinite(sample.timeMs) ? sample.timeMs : 0)));
  const width = 840; const ticks = Array.from({ length: 6 }, (_, index) => end * index / 5);
  const cursor = series.flatMap(signal => signal.samples).find(sample => sample.rawSequence === selectedSequence && Number.isFinite(sample.timeMs) && sample.timeMs >= 0);
  return <div className="engineering-chart">
    <div className="engineering-plot">
      <p className="signal-source">{sourceLabel} · markers are received observations; dashed connectors are step/linear display assumptions.</p>
      {shown.length === 0 ? <p>Select a signal from the legend.</p> : <svg viewBox={`0 0 ${width} ${shown.length * 138 + 35}`} aria-label="Signal chart with received samples">
        {shown.map((signal, index) => {
          const lane = buildLane(signal, width, end);
          return <g key={signal.id} transform={`translate(0 ${index * 138})`}>
            <text x="56" y="14" className="chart-label">{signal.label} ({signal.unit || "raw"})</text>
            {[0, 1, 2].map(tick => <g key={tick}><line className="chart-grid" x1="56" x2={width - 14} y1={24 + tick * 43} y2={24 + tick * 43}/><text className="chart-axis" x="48" y={28 + tick * 43} textAnchor="end">{(signal.maximum - tick * (signal.maximum - signal.minimum) / 2).toFixed(1)}</text></g>)}
            {ticks.map(tick => <line key={tick} className="chart-grid" x1={56 + tick / end * (width - 70)} x2={56 + tick / end * (width - 70)} y1="24" y2="110"/>)}
            {lane.paths.map((path, pathIndex) => <path key={pathIndex} d={path} fill="none" stroke={signal.colour} strokeWidth="1.5" strokeDasharray="5 3"/>)}
            {lane.points.map((point, pointIndex) => <circle key={`${point.rawSequence}:${pointIndex}`} data-raw-sequence={point.rawSequence} cx={point.x} cy={point.y} r={selectedSequence === point.rawSequence ? 5 : 3} fill={signal.colour} stroke={selectedSequence === point.rawSequence || point.outOfRange ? "var(--wb-text)" : "none"} role="button" tabIndex={0} aria-label={`${signal.label}, ${point.value} ${signal.unit}, ${point.timeMs} ms, raw frame ${point.rawSequence}${point.evidenceLabel ? `, ${point.evidenceLabel}` : ""}`} onClick={() => onSelect(point.rawSequence)} onKeyDown={event => { if (event.key === "Enter" || event.key === " ") { event.preventDefault(); onSelect(point.rawSequence); } }}><title>{`${point.value} ${signal.unit} at ${point.timeMs} ms · raw #${point.rawSequence}${point.evidenceLabel ? ` · ${point.evidenceLabel}` : ""}${point.outOfRange ? " · outside displayed scale" : ""}`}</title></circle>)}
            {cursor && <line className="chart-cursor" x1={56 + cursor.timeMs / end * (width - 70)} x2={56 + cursor.timeMs / end * (width - 70)} y1="24" y2="110"/>}
            {lane.rejected > 0 && <text x="56" y="130" className="chart-label">{lane.rejected} invalid observations omitted; connectors broken.</text>}
          </g>;
        })}
        {ticks.map(tick => <text key={tick} className="chart-axis" x={56 + tick / end * (width - 70)} y={shown.length * 138 + 4} textAnchor="middle">{Number(tick.toFixed(3))}</text>)}
        <text className="chart-label" x={width / 2} y={shown.length * 138 + 26} textAnchor="middle">{timeLabel}</text>
      </svg>}
    </div>
    <aside className="chart-legend" aria-label="Signal legend"><h3>Signals</h3><p>{legendLabel}</p>{series.map(signal => <label key={signal.id} className="chart-legend-row"><input type="checkbox" checked={visible(signal)} onChange={event => setVisibility(current => ({ ...current, [signal.id]: event.target.checked }))}/><span className="chart-swatch" style={{ background: signal.colour }}/><span>{signal.label}<small>{signal.samples.at(-1)?.value ?? "—"} {signal.unit}</small></span></label>)}<p>Click a marker or trace row to inspect its raw frame.</p></aside>
  </div>;
}
