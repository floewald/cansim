import type { Snapshot, ServoPreflight } from '../GuardedV2Monitor';
import type { BenchProject, Invoke } from './project';
export type PhysicalAction={kind:'workspaceInput';inputId:string;value:number}|{kind:'arm'|'neutral'|'disarm'|'cancelPending'}|{kind:'workspaceTarget';actionId:string};
export interface PhysicalState {snapshot:Snapshot|null; inventory:Snapshot[];initialized:boolean;busy:boolean;blocked:boolean;unavailable:boolean;unknownStart:boolean;stopUncertain:boolean;error:string|null;releaseArchive:string|null;}
export const servoChecks=[['externalPowerVerified','External regulated 5 V supply, at least 2 A'],['connectorPinoutVerified','Actual connector pinout checked'],['commonGroundVerified','Supply and ECU share ground'],['independentPowerOffVerified','Independent servo power-off available'],['mechanicalClearanceVerified','Horn and mechanism clear'],['ecuServoConfigVerified','Servo-enabled ECU image / GPIO verified; no boot pulse']] as const;
export function validPreflight(p:ServoPreflight){return /^[0-9a-f]{64}$/.test(p.ecuImageSha256)&&[18,19,23,25,26,27,32,33].includes(p.pwmGpio)&&servoChecks.every(([key])=>p[key]===true);}
/** Passive snapshots are observations, never retry permission. All transmission
 * stays in the existing native owner with the exact displayed selection. */
export class PhysicalSession {
 state:PhysicalState={snapshot:null,inventory:[],initialized:false,busy:false,blocked:false,unavailable:false,unknownStart:false,stopUncertain:false,error:null,releaseArchive:null};
 private listeners=new Set<()=>void>();private epoch=0;private reading=false;private blockedIds=new Set<string>();
 constructor(private invoke:Invoke){}
 subscribe=(fn:()=>void)=>{this.listeners.add(fn);return()=>{this.listeners.delete(fn);};};getSnapshot=()=>this.state;
 private publish(patch:Partial<PhysicalState>){this.state={...this.state,...patch};this.listeners.forEach(fn=>fn());}
 private validate(s:Snapshot,expected?:string){if(!s.attemptId||expected&&s.attemptId!==expected)throw Error('Reply belongs to another attempt');if(!Array.isArray(s.observations)||s.observations.length>128||s.workspaceActions?.actions.length!==undefined&&s.workspaceActions.actions.length!==2||s.servoDemo&&!validPreflight(s.servoDemo.preflight))throw Error('Invalid guarded snapshot');}
 private accept(s:Snapshot,expected?:string){this.validate(s,expected);this.publish({snapshot:s,unavailable:false,inventory:this.state.inventory.map(r=>r.attemptId===s.attemptId?s:r)});}
 private fail(error:unknown,block=true){const id=this.state.snapshot?.attemptId;if(block&&id)this.blockedIds.add(id);this.publish({error:String(error),...(block?{blocked:true}:{}),unavailable:true});}
 canStart(){const s=this.state;return s.initialized&&!s.busy&&!s.unknownStart&&!s.unavailable&&s.inventory.length<8&&!s.inventory.some(r=>!r.joined)&&(!s.snapshot||s.snapshot.joined);}
 can(kind:PhysicalAction['kind']){const {snapshot:s,busy,blocked,unavailable}=this.state;if(!s||busy||!s.connected||s.joined||s.operation!=='idle'||s.commandWaiting||!s.selectionToken)return false;
   if(kind==='disarm')return s.canDisarm;if(kind==='cancelPending')return s.canCancel;
   if(blocked||unavailable||s.error||s.commandUncertain||!s.workspaceActions)return false;
   if(kind==='arm')return s.canArm;
   if(kind==='neutral')return !!s.servoDemo&&s.canTarget;
   return s.canTarget&&!s.servoDemo?.neutralRequired;
 }
 canStop(){const {snapshot:s,busy,stopUncertain}=this.state;return !!s&&!busy&&!s.joined&&!s.commandWaiting&&s.operation==='idle'&&!stopUncertain;}
 async refresh(){if(this.state.busy||this.reading)return;this.reading=true;const epoch=this.epoch,id=this.state.snapshot?.attemptId;
   try{if(id){const s=await this.invoke<Snapshot>('get_guarded_v2_monitor',{attemptId:id});if(epoch===this.epoch)this.accept(s,id);}else{const rows=await this.invoke<Snapshot[]>('list_guarded_v2_monitors');if(epoch!==this.epoch)return;if(!Array.isArray(rows)||rows.length>8)throw Error('Invalid attempt inventory');rows.forEach(r=>this.validate(r));this.publish({inventory:rows,initialized:true,unavailable:false});}}
   catch(e){if(epoch===this.epoch)this.fail(e,!!id);}finally{this.reading=false;}
 }
 async list(){if(this.state.busy)return;this.publish({busy:true});this.epoch++;try{const rows=await this.invoke<Snapshot[]>('list_guarded_v2_monitors');if(!Array.isArray(rows)||rows.length>8)throw Error('Invalid attempt inventory');rows.forEach(r=>this.validate(r));this.publish({inventory:rows,initialized:true});}catch(e){this.fail(e,false);}finally{this.publish({busy:false});}}
 async select(id:string){if(this.state.busy||this.state.snapshot&&!this.state.snapshot.joined&&this.state.snapshot.attemptId!==id)return;this.epoch++;this.publish({busy:true});try{const s=await this.invoke<Snapshot>('get_guarded_v2_monitor',{attemptId:id});this.validate(s,id);const changed=this.state.snapshot?.attemptId!==id;this.accept(s,id);if(changed)this.publish({blocked:this.blockedIds.has(id),stopUncertain:false,error:null});}catch(e){this.fail(e);}finally{this.publish({busy:false});}}
 canRelease(id:string){const row=this.state.inventory.find(r=>r.attemptId===id);return !!row?.releasable&&!this.state.busy&&!this.state.unknownStart&&!this.blockedIds.has(id)&&!(this.state.stopUncertain&&this.state.snapshot?.attemptId===id);}
 async release(id:string){if(!this.canRelease(id))return;this.epoch++;this.publish({busy:true});try{const archive=await this.invoke<string|null>('release_guarded_v2_monitor',{attemptId:id});this.publish({releaseArchive:archive,inventory:this.state.inventory.filter(r=>r.attemptId!==id),...(this.state.snapshot?.attemptId===id?{snapshot:null}: {})});}catch(e){this.fail(e,false);}finally{this.publish({busy:false});}}
 async acknowledgeClosed(){const selected=this.state.snapshot;if(this.state.busy||!this.state.unknownStart||!selected?.joined)return;this.epoch++;this.publish({busy:true});try{const rows=await this.invoke<Snapshot[]>('list_guarded_v2_monitors');if(!Array.isArray(rows)||rows.length>8)throw Error('Invalid attempt inventory');rows.forEach(r=>this.validate(r));this.publish({inventory:rows});if(rows.some(r=>!r.joined)||!rows.some(r=>r.attemptId===selected.attemptId&&r.joined))throw Error('The reviewed attempt and all source resources must be closed first');this.publish({unknownStart:false,unavailable:false,error:null});}catch(e){this.fail(e,false);}finally{this.publish({busy:false});}}
 async start(document:string,preflight:ServoPreflight|null,isolated:boolean){if(!this.canStart()||!isolated||preflight&&!validPreflight(preflight))return;this.epoch++;this.publish({busy:true,error:null});let issued=false;let attempt:string|undefined;
   try{const prepared=await this.invoke<{document:string;physicalIssue:string|null}>('prepare_servo_workbench',{document});if(prepared.physicalIssue)throw Error(prepared.physicalIssue);const bench:BenchProject=JSON.parse(prepared.document),g=bench.gateway!;
     if(preflight&&bench.workspace.actions.some(a=>a.target_ticks<400||a.target_ticks>600))throw Error('Powered servo presets must be 400–600 ticks');
     if(preflight&&bench.workspace.panel.widgets.some(w=>w.kind==='target_input'&&(w.minimum<400||w.maximum>600)))throw Error('Powered servo input range must be within 400–600 ticks');
     const rows=await this.invoke<Snapshot[]>('list_guarded_v2_monitors');if(!Array.isArray(rows)||rows.length>8)throw Error('Invalid attempt inventory');rows.forEach(r=>this.validate(r));this.publish({inventory:rows});if(rows.length>=8)throw Error('Release a closed session before starting another measurement');if(rows.some(r=>!r.joined))throw Error('An existing measurement must be selected and closed first');
     const setup=await this.invoke<{revision:string}>('get_can_hardware_setup');
     const installed=await this.invoke<{revision:string}>('save_can_hardware_binding',{expectedRevision:setup.revision,binding:{network:bench.network,providerKey:g.provider,endpoint:g.endpoint,channel:g.channel,nominalBitrateBps:g.nominal_bitrate_bps}});
     issued=true;
     const s=await this.invoke<Snapshot>('start_configured_guarded_v2_monitor',{request:{network:bench.network,setupRevision:installed.revision,isolatedBench:true,servoDisconnected:preflight===null,...(preflight?{servoPreflight:preflight}:{}),recordTraffic:true,serialDiagnostics:true}});
     this.validate(s);if(s.port!==g.endpoint||s.configuredNetwork!==bench.network)throw Error('Start reply does not match the reviewed gateway');
     attempt=s.attemptId;this.accept(s);this.publish({inventory:[...rows,s],blocked:false,unknownStart:false,stopUncertain:false});
     if(!s.connected||!s.canArm||!s.selectionToken)throw Error(s.error??'Gateway did not become ready; inspect and close this attempt');
     const bound=await this.invoke<Snapshot>('bind_guarded_v2_servo_workbench',{attemptId:attempt,selectionToken:s.selectionToken,document:prepared.document});this.accept(bound,attempt);
     if(!bound.workspaceActions)throw Error('Panel binding was not confirmed');
   }catch(e){if(issued&&!attempt)this.publish({unknownStart:true});this.fail(e,issued);}finally{this.publish({busy:false});}
 }
 async command(action:PhysicalAction){if(!this.can(action.kind))return;const s=this.state.snapshot!;if(action.kind==='workspaceTarget'&&!s.workspaceActions?.actions.some(a=>a.id===action.actionId))return;if(action.kind==='workspaceInput'&&!s.workspaceActions?.panel?.widgets.some(w=>w.kind==='targetInput'&&w.inputId===action.inputId&&Number.isInteger(action.value)&&action.value>=w.minimum&&action.value<=w.maximum&&(action.value-w.minimum)%w.step===0))return;this.epoch++;this.publish({busy:true});try{const next=await this.invoke<Snapshot>('command_guarded_v2',{attemptId:s.attemptId,selectionToken:s.selectionToken,action});this.accept(next,s.attemptId);}catch(e){this.fail(e);}finally{this.publish({busy:false});}}
 async stop(){if(!this.canStop())return;const id=this.state.snapshot!.attemptId;this.epoch++;this.publish({busy:true});try{const next=await this.invoke<Snapshot>('stop_guarded_v2_measurement',{attemptId:id});this.accept(next,id);if(!next.joined)throw Error('Measurement closure is not confirmed');}catch(e){this.publish({stopUncertain:true});this.fail(e);}finally{this.publish({busy:false});}}
 async close(){const s=this.state.snapshot;if(!s||s.joined||this.state.busy||s.operation!=='idle')return;this.epoch++;this.publish({busy:true});try{this.accept(await this.invoke<Snapshot>('close_guarded_v2_monitor',{attemptId:s.attemptId}),s.attemptId);}catch(e){this.fail(e);}finally{this.publish({busy:false});}}
}
