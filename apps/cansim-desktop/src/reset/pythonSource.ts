import type {BenchProject} from './project';

// JSON string literals are also Python string literals. Never interpolate user
// labels as identifiers or code; action IDs may contain hyphens or keywords.
const quote=(text:string)=>JSON.stringify(text);
const sources=new Set(['motor.requested_target_ticks','motor.reported_target_ticks','motor.reported_actual_ticks','motor.status_available']);
export function projectPython(project:BenchProject) {
 const w=project.workspace;
 const actions=w.actions.map((a,i)=>`preset_${i+1} = TargetAction(id=${quote(a.id)}, target_ticks=${a.target_ticks})`);
 const cycle=project.virtual_cycle_ms;
 const config=[
  '# config/workspace.py — generated from the current bench draft',
  '# Generate with examples/motor-workspace/generate.py; no live execution.',
  '# Controller: panel-driven targets; CAN encoding belongs to the native profile.',
  ...actions,
  ...(cycle===null?[]:['', '# Optional virtual-clock sender; never a physical transmit timer.', 'target = Signal(name="Target")', `command = CyclicMessage(name="Controller target", signal=target, period_ms=${cycle})`]),
  '', 'workspace = MotorWorkspace(', `    name=${quote(project.name)},`,
  `    status_period_ms=${w.status_period_ms},`, `    actions=(${w.actions.map((_,i)=>`preset_${i+1}`).join(', ')}),`,
  ...(cycle===null?[]:['    cyclic_command=command,']), ')', '',
 ].join('\n');
 const panel=[
  '# panels/main.py — controls and readouts',
  `panel = Panel(title=${quote(w.panel.title)})`,
  ...w.panel.widgets.map(widget=>{
   if(widget.kind==='target_input')return `panel.target_input(${quote(widget.label)}, id=${quote(widget.input_id)}, minimum=${widget.minimum}, maximum=${widget.maximum}, step=${widget.step}, initial=${widget.initial})`;
   if(widget.kind==='button')return `panel.button(${quote(widget.label)}, action=actions[${quote(widget.action_id)}])`;
   if(!sources.has(widget.source))throw Error('Unsupported signal in panel definition');
   if(widget.kind==='gauge')return `panel.gauge(${quote(widget.label)}, source=${widget.source}, minimum=${widget.minimum}, maximum=${widget.maximum})`;
   return `panel.${widget.kind}(\n    ${quote(widget.label)}, source=${widget.source},\n)`;
  }), '',
 ].join('\n');
 return {config,panel};
}
