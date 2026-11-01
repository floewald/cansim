import { useEffect, useId, useRef, useState } from 'react';
import { Checkbox } from '@fluentui/react-components';
import { buildLane, type ChartSeries } from '../chartModel';

export function SignalPlot({series, visible, onVisibility, selected, onSelect, clockLabel = 'Virtual time (s)', emptyLabel = 'Start, then step to receive samples.'}: {
  clockLabel?: string; emptyLabel?: string;
  series: ChartSeries[]; visible: Record<string, boolean>; onVisibility: (id: string, value: boolean) => void;
  selected: string | null; onSelect: (sequence: string) => void;
}) {
  const clip = useId();
  const svg = useRef<SVGSVGElement>(null);
  const [size, setSize] = useState({width:800, height:280});
  useEffect(() => {
    if (!svg.current) return;
    const observer = new ResizeObserver(([entry]) => {
      const width = Math.round(entry.contentRect.width), height = Math.round(entry.contentRect.height);
      if (width > 0 && height > 0) setSize(old => old.width === width && old.height === height ? old : {width,height});
    });
    observer.observe(svg.current);
    return () => observer.disconnect();
  }, []);
  const samples = series.flatMap(item => item.samples);
  const end = Math.max(1000, ...samples.map(sample => sample.timeMs));
  const start = Math.max(0, end - 5000);
  const {width, height} = size;
  const bottom = height - 52;
  const y = (value: number) => bottom - value / 1000 * (bottom - 24);
  const x = (time: number) => 56 + (time - start) / (end - start) * (width - 70);
  const cursor = samples.find(sample => sample.rawSequence === selected);
  return <div className="reset-plot" aria-label="Signal chart">
    <div className="reset-plot-main">
      <div className="reset-axis-label">Model stroke · ticks</div>
      <svg ref={svg} viewBox={`0 0 ${width} ${height}`} role="group" aria-label="Received model position and target. Points are samples; dashed lines connect them.">
        <defs><clipPath id={clip}><rect x="56" y="19" width={width-70} height={bottom-14}/></clipPath></defs>
        {[0,250,500,750,1000].map(value => <g key={value}><line className="reset-grid" x1="56" x2={width-14} y1={y(value)} y2={y(value)}/><text x="44" y={y(value)+4} textAnchor="end">{value}</text></g>)}
        {[0,1,2,3,4,5].map(index => {const time = start+(end-start)*index/5; return <g key={index}><line className="reset-grid" x1={x(time)} x2={x(time)} y1="24" y2={bottom}/><text x={x(time)} y={height-28} textAnchor="middle">{(time/1000).toFixed(1)}</text></g>;})}
        <text x={(width+42)/2} y={height-4} textAnchor="middle">{clockLabel}</text>
        {cursor && <line className="reset-cursor" x1={x(cursor.timeMs)} x2={x(cursor.timeMs)} y1="24" y2={bottom}/>}
        <g clipPath={`url(#${clip})`}>
          {series.filter(signal => visible[signal.id] !== false).map(signal => {
            const lane = buildLane(signal, width, end, {startMs: start, endMs: end});
            // Reuse the established step/segment geometry, adapting its lane
            // height only. Markers remain the original received observations.
            return <g key={signal.id} style={{color: signal.colour}}>
              <g transform={`translate(0,${24-24*(bottom-24)/86}) scale(1,${(bottom-24)/86})`}>{lane.paths.map((path,index) => <path key={index} d={path} fill="none" stroke="currentColor" strokeWidth="1.5" strokeDasharray="5 4" vectorEffect="non-scaling-stroke"/>)}</g>
              {lane.points.map(point => <circle key={`${point.rawSequence}:${point.timeMs}`} cx={point.x} cy={y(point.value)} r={point.rawSequence === selected ? 5 : 3.5}
                fill="currentColor" stroke="var(--plot)" strokeWidth="1.2" role="button" tabIndex={0} aria-label={`${signal.label} ${point.value} ticks at ${point.timeMs} ms, frame ${point.rawSequence}`}
                onClick={() => onSelect(point.rawSequence)} onKeyDown={event => {if(event.key==='Enter'||event.key===' '){event.preventDefault();onSelect(point.rawSequence);}}}>
                <title>{signal.label}: {point.value} ticks · {point.timeMs} ms · #{point.rawSequence}</title>
              </circle>)}
            </g>;
          })}
        </g>
      </svg>
      {!samples.length && <div className="reset-chart-empty">{emptyLabel}</div>}
      <div className="reset-chart-key"><span>● Samples</span><span>┄ Assumed hold</span></div>
    </div>
    <aside className="reset-legend" aria-label="Signal visibility"><h3>Signals</h3>
      {series.map(signal => <div className="reset-legend-row" key={signal.id}>
        <Checkbox checked={visible[signal.id] !== false} aria-label={`Show ${signal.label}`} onChange={(_,data) => onVisibility(signal.id, data.checked === true)}
          label={<span style={{color: signal.colour}}>{signal.label}</span>}/>
        <div className="reset-legend-value">{signal.samples.at(-1)?.value ?? '—'} <small>ticks</small></div>
      </div>)}
      <small>Latest received</small>
    </aside>
  </div>;
}
