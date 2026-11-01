export interface DockRect {left:number;top:number;width:number;height:number;}
export type DockPosition='left'|'right'|'top'|'bottom'|'center';

/** A visible half-pane preview for splitting; the middle groups tabs.
 * No global drag state or browser data transfer is involved. */
export function dockDropZone(rect:DockRect,x:number,y:number):({position:DockPosition;rect:DockRect})|null {
  const {left,top,width,height}=rect;
  if(width<=0||height<=0||x<left||x>left+width||y<top||y>top+height)return null;
  const horizontal=(x-left)/width,vertical=(y-top)/height;
  const position:DockPosition=horizontal<.2?'left':horizontal>.8?'right':vertical<.2?'top':vertical>.8?'bottom':'center';
  return {position,rect:{
    left:left+(position==='right'?width/2:0),
    top:top+(position==='bottom'?height/2:0),
    width:position==='left'||position==='right'?width/2:width,
    height:position==='top'||position==='bottom'?height/2:height,
  }};
}
