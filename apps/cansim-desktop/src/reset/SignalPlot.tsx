import {useEffect,useId,useRef,useState} from 'react';
import {Button,Checkbox} from '@fluentui/react-components';
import {buildLane,type ChartSeries} from '../chartModel';
import {chartAxes,chartPreferenceKey,parseChartPreferences} from './chartPreferences';
import {ChartOptions} from './ChartOptions';

export function SignalPlot({series,visible,onVisibility,selected,onSelect,clockLabel='Virtual time (s)',emptyLabel='Start, then step to receive samples.',legendLabel='Latest received'}:{
 legendLabel?:string;clockLabel?:string;emptyLabel?:string;series:ChartSeries[];visible:Record<string,boolean>;onVisibility:(id:string,value:boolean)=>void;
 selected:string|null;onSelect:(sequence:string)=>void;
}){
 const clip=useId(),svg=useRef<SVGSVGElement>(null);
 const [size,setSize]=useState({width:800,height:280}),[options,setOptions]=useState<ChartSeries[]|null>(null),[saveError,setSaveError]=useState(false);
 const [preferences,setPreferences]=useState(()=>{try{return parseChartPreferences(localStorage.getItem(chartPreferenceKey));}catch{return parseChartPreferences(null);}});
 useEffect(()=>{if(!svg.current)return;const observer=new ResizeObserver(([entry])=>{const width=Math.round(entry.contentRect.width),height=Math.round(entry.contentRect.height);if(width>70&&height>0)setSize(old=>old.width===width&&old.height===height?old:{width,height});});observer.observe(svg.current);return()=>observer.disconnect();},[]);
 const samples=series.flatMap(item=>item.samples).filter(s=>Number.isFinite(s.timeMs)&&s.timeMs>=0&&Number.isFinite(s.value));
 const end=Math.max(1000,...samples.map(s=>s.timeMs)),start=Math.max(0,end-5000),axes=chartAxes(series,visible,preferences);
 const width=size.width,height=Math.max(size.height,axes.length*90+40),laneHeight=(height-42)/Math.max(1,axes.length);
 const x=(time:number)=>56+(time-start)/(end-start)*(width-70),cursor=samples.find(s=>s.rawSequence===selected);
 return <div className="reset-plot" aria-label="Signal chart"><div className="reset-plot-main">
 <svg ref={svg} style={{minHeight:Math.max(120,axes.length*90+40)}} viewBox={`0 0 ${width} ${height}`} role="group" aria-label="Received signals. Points are samples; dashed lines connect them.">
 {axes.map((axis,index)=>{const top=index*laneHeight+24,bottom=(index+1)*laneHeight-12,y=(v:number)=>bottom-(v-axis.min)/(axis.max-axis.min)*(bottom-top),scale=(bottom-top)/86;
 return <g key={axis.id}><defs><clipPath id={`${clip}-${index}`}><rect x="53" y={top-5} width={width-64} height={bottom-top+10}/></clipPath></defs>
 <text x="56" y={top-10}>{axis.label}{axis.label===axis.unit?'':` · ${axis.unit}`}</text>
 {[0,1,2,3,4].map(t=>{const v=axis.min+(axis.max-axis.min)*t/4;return <g key={t}><line className="reset-grid" x1="56" x2={width-14} y1={y(v)} y2={y(v)}/><text x="44" y={y(v)+4} textAnchor="end">{Number(v.toPrecision(4))}</text></g>;})}
 {[0,1,2,3,4,5].map(i=><line key={i} className="reset-grid" x1={x(start+(end-start)*i/5)} x2={x(start+(end-start)*i/5)} y1={top} y2={bottom}/>)}
 {cursor&&cursor.timeMs>=start&&cursor.timeMs<=end&&<line className="reset-cursor" x1={x(cursor.timeMs)} x2={x(cursor.timeMs)} y1={top} y2={bottom}/>}
 <g clipPath={`url(#${clip}-${index})`}>{axis.series.map(signal=>{const lane=buildLane({...signal,minimum:axis.min,maximum:axis.max},width,end,{startMs:start,endMs:end});return <g key={signal.id} style={{color:signal.colour}}>
 <g transform={`translate(0,${top-24*scale}) scale(1,${scale})`}>{lane.paths.map((path,i)=><path key={i} d={path} fill="none" stroke="currentColor" strokeWidth="1.5" strokeDasharray="5 4" vectorEffect="non-scaling-stroke"/>)}</g>
 {lane.points.map(point=><circle key={`${point.rawSequence}:${point.timeMs}`} cx={point.x} cy={top+(point.y-24)*scale} r={point.rawSequence===selected?5:3.5} fill={point.outOfRange?'var(--plot)':'currentColor'} stroke={point.outOfRange?'currentColor':'var(--plot)'} strokeWidth="1.2" role="button" tabIndex={0} aria-label={`${signal.label} ${point.value} ${signal.unit} at ${point.timeMs} ms, frame ${point.rawSequence}${point.outOfRange?', outside Y range':''}`} onClick={()=>onSelect(point.rawSequence)} onKeyDown={e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();onSelect(point.rawSequence);}}}><title>{signal.label}: {point.value} {signal.unit} · {point.timeMs} ms · #{point.rawSequence}{point.outOfRange?' · outside Y range':''}</title></circle>)}
 </g>;})}</g></g>;})}
 {[0,1,2,3,4,5].map(i=><text key={i} x={x(start+(end-start)*i/5)} y={height-24} textAnchor="middle">{((start+(end-start)*i/5)/1000).toFixed(1)}</text>)}<text x={(width+42)/2} y={height-4} textAnchor="middle">{clockLabel}</text>
 </svg>
 {(!samples.length||!axes.length)&&<div className="reset-chart-empty">{axes.length?emptyLabel:'Select a signal to display.'}</div>}
 <div className="reset-chart-key"><span>● Samples</span><span>┄ Assumed hold</span><span>○ Outside range</span></div>
 </div><aside className="reset-legend" aria-label="Signal visibility"><div className="reset-legend-heading"><h3>Signals</h3><Button size="small" appearance="subtle" aria-label="Chart options" onClick={()=>setOptions(series.map(signal=>{const variable=/^var\((--[\w-]+)\)$/.exec(signal.colour);return {...signal,colour:variable&&svg.current?getComputedStyle(svg.current).getPropertyValue(variable[1]).trim():signal.colour};}))}>⚙</Button></div>
 {series.map(signal=><div className="reset-legend-row" key={signal.id}><Checkbox checked={visible[signal.id]!==false} aria-label={`Show ${signal.label}`} onChange={(_,d)=>onVisibility(signal.id,d.checked===true)} label={<span style={{color:preferences.colors[signal.id]??signal.colour}}>{signal.label}</span>}/><div className="reset-legend-value">{signal.samples.at(-1)?.value??'—'} <small>{signal.unit}</small></div></div>)}<small>{legendLabel}</small>{saveError&&<p role="alert">Chart preferences could not be saved.</p>}</aside>
 {options&&<ChartOptions series={options} value={preferences} onClose={()=>setOptions(null)} onSave={p=>{setPreferences(p);try{localStorage.setItem(chartPreferenceKey,JSON.stringify(p));setSaveError(false);}catch{setSaveError(true);}}}/>}
 </div>;
}
