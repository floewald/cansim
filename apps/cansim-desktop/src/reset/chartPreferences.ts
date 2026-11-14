import type {ChartSeries} from '../chartModel';
export type AxisRange={mode:'auto'}|{mode:'manual';min:number;max:number};
export interface ChartPreferences {version:1;layout:'overlay'|'stacked';colors:Record<string,string>;ranges:Record<string,AxisRange>;}
export const chartPreferenceKey='cansim.reset.chart.v1';
export const defaultChartPreferences=():ChartPreferences=>({version:1,layout:'overlay',colors:{},ranges:{}});
export function validRange(value:unknown):value is AxisRange {
 const r=value as AxisRange|undefined;
 return !!r&&(r.mode==='auto'||r.mode==='manual'&&Number.isFinite(r.min)&&Number.isFinite(r.max)&&r.max>r.min&&Math.abs(r.min)<=1e12&&Math.abs(r.max)<=1e12);
}
export function parseChartPreferences(raw:string|null):ChartPreferences {
 const result=defaultChartPreferences();
 try {const p=JSON.parse(raw??'null');if(!p||p.version!==1)return result;
  if(p.layout==='stacked')result.layout='stacked';
  for(const [id,color] of Object.entries(p.colors??{}).slice(0,64))if(id.length<=100&&typeof color==='string'&&/^#[0-9a-f]{6}$/i.test(color))result.colors[id]=color;
  for(const [id,range] of Object.entries(p.ranges??{}).slice(0,64))if(id.length<=100&&validRange(range))result.ranges[id]=range;
 }catch{/* An old or damaged local preference must not prevent opening a run. */}
 return result;
}
export interface PlotAxis {id:string;label:string;unit:string;min:number;max:number;series:ChartSeries[];}
export function chartAxes(series:ChartSeries[],visible:Record<string,boolean>,preferences:ChartPreferences):PlotAxis[] {
 const groups=new Map<string,ChartSeries[]>();
 for(const original of series){if(visible[original.id]===false)continue;const s={...original,colour:preferences.colors[original.id]??original.colour};
  const key=preferences.layout==='stacked'?s.id:`unit:${s.unit}`;
  groups.set(key,[...(groups.get(key)??[]),s]);
 }
 return [...groups].map(([id,items])=>{
  const configured=preferences.ranges[id],values=items.flatMap(s=>s.samples.filter(v=>Number.isFinite(v.value)&&Number.isFinite(v.timeMs)&&v.timeMs>=0).map(v=>v.value));
  let min=Math.min(...items.map(s=>s.minimum)),max=Math.max(...items.map(s=>s.maximum));
  if(configured?.mode==='manual'&&validRange(configured)){min=configured.min;max=configured.max;}
  else if(values.length){min=Math.min(...values);max=Math.max(...values);const pad=Math.max((max-min)*.05,max===min?Math.max(1,Math.abs(max)*.05):0);min-=pad;max+=pad;}
  if(!Number.isFinite(min)||!Number.isFinite(max)||min>=max){min=0;max=1;}
  return {id,label:items.length===1?items[0].label:items[0].unit,unit:items[0].unit,min,max,series:items};
 });
}
