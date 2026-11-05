import type {Placement} from './project';

const initialPositions = [
  {id:'controller', x:5, y:30},
  {id:'gateway', x:42, y:30},
  {id:'ecu', x:88, y:30}
];

const slots = [64, 96].flatMap(y => [3, 33, 63, 93].map(x => ({x, y})));

export function placeBenchNode(id:string, placement:Placement[]):Placement {
  // Prefer an open slot, even when the user moved other tiles off the grid.
  const distance = (slot:{x:number;y:number}) => Math.min(...placement.map(p =>
    Math.max(Math.abs(p.x-slot.x)/24, Math.abs(p.y-slot.y)/28)));
  const slot = slots.find(s => distance(s) >= 1)
    ?? slots.reduce((best,s) => distance(s)>distance(best)?s:best);
  return {id,...slot};
}

export function arrangeBench(nodeIds:string[]):Placement[] {
  return [...initialPositions.map(p=>({...p})), ...nodeIds.map((id,i)=>({id,...slots[i]}))];
}
