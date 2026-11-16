import {useRef,useState,type PointerEvent} from 'react';
import type {BenchProject,Placement,ProjectStore} from './project';

type Props={project:BenchProject;store:ProjectStore;selected:string|null;onSelect:(id:string|null)=>void;disabled:boolean;onGateway:()=>void};
type Drag={id:string;start:Placement;pointer:{x:number;y:number};latest:Placement|null};
const clamp=(n:number)=>Math.max(0,Math.min(100,Math.round(n)));
const xScale=7.9,yScale=4.2;
const coords=(p:Placement)=>({x:16+p.x*xScale,y:24+p.y*yScale});
const arrows:Record<string,[number,number]>={ArrowLeft:[-2,0],ArrowRight:[2,0],ArrowUp:[0,-2],ArrowDown:[0,2]};
function svgPoint(e:PointerEvent<SVGGElement>) {
  const svg=e.currentTarget.ownerSVGElement,ctm=svg?.getScreenCTM();
  if(!svg||!ctm)return null;
  const point=svg.createSVGPoint();point.x=e.clientX;point.y=e.clientY;
  return point.matrixTransform(ctm.inverse());
}
function Symbol({id}:{id:string}) {
  if(id==='controller')return <><rect width="32" height="22" rx="2"/><path d="M16 22v6M7 28h18"/></>;
  if(id==='gateway')return <><rect x="4" y="2" width="24" height="24" rx="2"/><path d="M0 8h4M0 20h4M28 8h4M28 20h4M10 0v2M22 0v2M10 26v4M22 26v4"/></>;
  return <><rect x="3" y="2" width="26" height="24"/><path d="M8 10h16M8 17h10M0 7h3M0 20h3M29 7h3M29 20h3"/></>;
}

export function BenchTopology({project,store,selected,onSelect,disabled,onGateway}:Props) {
  const drag=useRef<Drag|null>(null);
  const [preview,setPreview]=useState<Placement|null>(null);
  const positions=project.placement.map(p=>preview?.id===p.id?preview:p);
  const at=(id:string)=>coords(positions.find(p=>p.id===id)!);

  function move(p:Placement) {
    if(disabled||store.state.busy)return;
    const placement=project.placement.map(old=>old.id===p.id?p:old);
    void store.commit({...project,placement});
  }
  function endDrag() {drag.current=null;setPreview(null);}
  function tile(p:Placement) {
    const {id}=p,point=coords(p),extra=project.nodes?.find(n=>n.id===id);
    const name=extra?.name??(id==='controller'?project.controller:id==='ecu'?project.ecu:project.gateway?'ESP32 gateway':'Add gateway');
    const role=extra?(extra.message?(extra.behavior?.kind??'On demand')+' · 0x'+extra.message.can_id.toString(16).toUpperCase():'Listener')
      :id==='controller'?'PC · simulated controller':id==='gateway'?(project.gateway?'USB → CAN · configured':'Optional gateway'):'Motor target v1 · ECU';
    return <g key={id} role="button" tabIndex={0} aria-label={`Select ${name}; arrow keys move`} aria-pressed={selected===id}
      className={`bench-node ${selected===id?'selected':''} ${id==='gateway'&&!project.gateway?'placeholder':''}`}
      transform={`translate(${point.x},${point.y})`} onClick={()=>onSelect(id)}
      onDoubleClick={()=>{if(id==='gateway'&&!disabled)onGateway();}}
      onKeyDown={e=>{
        if(e.key==='Enter'||e.key===' '){e.preventDefault();onSelect(id);return;}
        const delta=arrows[e.key];if(!delta||disabled)return;
        e.preventDefault();onSelect(id);move({id,x:clamp(p.x+delta[0]),y:clamp(p.y+delta[1])});
      }}
      onPointerDown={e=>{
        onSelect(id);if(disabled||e.button!==0)return;
        const pointer=svgPoint(e);if(!pointer)return;
        e.currentTarget.setPointerCapture(e.pointerId);
        drag.current={id,start:p,pointer,latest:null};
      }}
      onPointerMove={e=>{
        const current=drag.current;if(disabled||current?.id!==id)return;
        const pointer=svgPoint(e);if(!pointer)return;
        const next={id,x:clamp(current.start.x+(pointer.x-current.pointer.x)/xScale),y:clamp(current.start.y+(pointer.y-current.pointer.y)/yScale)};
        if(next.x===current.start.x&&next.y===current.start.y&&!current.latest)return;
        store.clearNetworkCheck();current.latest=next;setPreview(next);
      }}
      onPointerUp={()=>{const next=drag.current?.latest;endDrag();if(next)move(next);}}
      onPointerCancel={endDrag} onLostPointerCapture={endDrag}>
      <title>{name} · {role}</title><rect width="180" height="112" rx="4"/>
      <g transform="translate(74 15)" fill="none" stroke="currentColor" strokeWidth="2"><Symbol id={id}/></g>
      <text x="90" y="68" textAnchor="middle" className="bench-node-name" clipPath="url(#bench-label-clip)">{Array.from(name).length>22?Array.from(name).slice(0,21).join('')+'…':name}</text>
      <text x="90" y="91" textAnchor="middle" className="bench-node-role">{role}</text>
    </g>;
  }
  const controller=at('controller'),gateway=at('gateway'),ecu=at('ecu');
  // A configured gateway attaches as a physical adapter. The isolated check
  // registers the controller, motor and added nodes on their shared network.
  const busY=282;
  return <svg role="group" viewBox="0 0 1000 600" aria-label="Bench network topology">
    <defs><clipPath id="bench-label-clip"><rect x="7" y="48" width="166" height="28"/></clipPath><pattern id="bench-grid" width="20" height="20" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r=".8" fill="var(--border)"/></pattern></defs>
    <rect width="1000" height="600" fill="url(#bench-grid)" onClick={()=>onSelect(null)}/>
    {project.version!==4&&<path className="bench-usb" d={`M${controller.x+180} ${controller.y+56} C${controller.x+235} ${controller.y+56},${gateway.x-55} ${gateway.y+56},${gateway.x} ${gateway.y+56}`}/>}
    {project.nodes?.length?<g aria-label={project.network}>
      <path className="bench-can" d={`M28 ${busY} H972`}/>
      {positions.filter(p=>project.version===4?!!project.nodes.find(n=>n.id===p.id):p.id!=='gateway'||project.gateway).map(p=>{
        const {x,y}=coords(p);return <path key={p.id} className="bench-can-drop" d={`M${x+90} ${y+56} V${busY}`}/>;
      })}
    </g>:<path className="bench-can" d={`M${gateway.x+180} ${gateway.y+56} C${gateway.x+235} ${gateway.y+56},${ecu.x-55} ${ecu.y+56},${ecu.x} ${ecu.y+56}`}/>}
    {positions.filter(p=>project.version!==4||project.nodes.some(n=>n.id===p.id)).map(tile)}
  </svg>;
}
