import {useRef,useState} from 'react';
import {createPortal} from 'react-dom';
import type {IDockviewPanelHeaderProps} from 'dockview-react';
import {dockDropZone,type DockRect,type DockPosition} from './dockPointer';

/** Use pointer capture in WKWebView instead of platform HTML drag-and-drop.
 * Dockview still owns all grouping, sizing and serialization. */
export function DockTab({api,containerApi}:IDockviewPanelHeaderProps) {
  const gesture=useRef<{x:number;y:number;moved:boolean}|null>(null);
  const [preview,setPreview]=useState<{rect:DockRect;position:DockPosition}|null>(null);
  function destination(x:number,y:number) {
    for(const group of containerApi.groups) {
      const zone=dockDropZone(group.element.getBoundingClientRect(),x,y);
      if(zone&&!(group===api.group&&group.size===1))return {group,...zone};
    }
    return null;
  }
  function cancel(){gesture.current=null;setPreview(null);}
  return <div className="reset-dock-tab" onPointerDown={event=>{
    if(event.button!==0)return;
    event.preventDefault();event.stopPropagation();api.setActive();
    gesture.current={x:event.clientX,y:event.clientY,moved:false};
    event.currentTarget.setPointerCapture(event.pointerId);
  }} onPointerMove={event=>{
    const start=gesture.current;if(!start)return;
    if(Math.hypot(event.clientX-start.x,event.clientY-start.y)>5)start.moved=true;
    if(start.moved)setPreview(destination(event.clientX,event.clientY));
  }} onPointerUp={event=>{
    const moved=gesture.current?.moved,target=moved?destination(event.clientX,event.clientY):null;
    cancel();
    if(target)api.moveTo({group:target.group,position:target.position});
  }} onPointerCancel={cancel} onLostPointerCapture={cancel} onKeyDown={event=>{if(event.key==='Escape')cancel();}}>
    <span>{api.title}</span>
    <button type="button" aria-label={`Close ${api.title}`} onPointerDown={event=>event.stopPropagation()} onClick={event=>{event.stopPropagation();api.close();}}>×</button>
    {preview&&createPortal(<div className="reset-dock-preview" style={preview.rect}><span>{preview.position==='center'?'Group tabs':`Split ${preview.position}`}</span></div>,document.body)}
  </div>;
}
