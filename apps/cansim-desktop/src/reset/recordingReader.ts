import {checkedPage,virtualJobOwner,type VirtualRecordingPage,type VirtualWorkspaceJob} from '../VirtualWorkspaceRecordings';
import type {Invoke} from './project';
export interface ReviewState {catalog:{id:string;label:string}[];selected:string|null;inspection:string|null;page:VirtualRecordingPage|null;offset:string;history:string[];busy:boolean;error:string|null;job:VirtualWorkspaceJob|null;pending:boolean;unknownAdmission:boolean;}
type Pending={kind:'discover'}|{kind:'open'}|{kind:'page';inspection:string;recording:string;first:string;history:string[]};
/** Own every admitted reader job until it settles, independently of its dialog.
 * Historical handles only: there is deliberately no run/control command here. */
export class RecordingReview {
 state:ReviewState={catalog:[],selected:null,inspection:null,page:null,offset:'1',history:[],busy:false,error:null,job:null,pending:false,unknownAdmission:false};
 private listeners=new Set<()=>void>();private owner:string|null=null;private request:Pending|null=null;
 constructor(private invoke:Invoke,private wait=()=>new Promise<void>(resolve=>setTimeout(resolve,250)),private maxPolls=240){}
 subscribe=(fn:()=>void)=>{this.listeners.add(fn);return()=>{this.listeners.delete(fn);};};getSnapshot=()=>this.state;
 private publish(p:Partial<ReviewState>){this.state={...this.state,...p};this.listeners.forEach(fn=>fn());}
 private finish(job:VirtualWorkspaceJob){
  const request=this.request;if(!request)throw Error('No pending recording request');
  if(job.state==='running')throw Error('Read is still pending. Check read status to continue.');
  this.request=null;this.publish({pending:false});
  if(job.state!=='succeeded')throw Error(job.error??'Recording read failed');
  if(request.kind==='discover'){
   const rows=job.catalog;if(!Array.isArray(rows)||rows.length>128||rows.some(r=>!r.id||typeof r.label!=='string')||new Set(rows.map(r=>r.id)).size!==rows.length)throw Error('Invalid recording catalog');
   this.publish({catalog:rows,selected:null,page:null,history:[],offset:'1'});return;
  }
  // Preserve an acquired handle even if the page is malformed. Done can still
  // release it; validation failure is never permission to leak another reader.
  if(request.kind==='open'){
   if(!job.inspectionId)throw Error('Recording opened without an inspection handle');
   this.publish({inspection:job.inspectionId});
  }else if(job.inspectionId!==request.inspection||job.page?.recordingId!==request.recording)throw Error('Recording page belongs to another inspection');
  if(!job.page)throw Error('Recording opened without a page');
  this.publish({page:checkedPage(job.page),...(request.kind==='page'?{offset:request.first,history:request.history}:{})});
 }
 private async poll(job:VirtualWorkspaceJob){
  const id=job.id;
  for(let i=0;job.state==='running'&&i<this.maxPolls;i++){
   await this.wait();const next=await this.invoke<VirtualWorkspaceJob>('get_virtual_workspace_job',{jobId:id});
   if(next.id!==id)throw Error('Recording reply belongs to another job');job=next;this.publish({job});
  }
  this.finish(job);
 }
 private async admit(request:Pending,command:string,args:Record<string,unknown>={}){
  this.request=request;this.publish({pending:true,job:null});
  let job:VirtualWorkspaceJob;
  try{job=await this.invoke<VirtualWorkspaceJob>(command,args);}catch(e){this.publish({unknownAdmission:true});throw Error(`Read admission reply lost; no retry was issued. ${String(e)}`);}
  const owner=virtualJobOwner(job.id);if(!owner||this.owner&&this.owner!==owner){this.publish({unknownAdmission:true});throw Error('Recording reply belongs to another owner');}
  this.owner=owner;this.publish({job});await this.poll(job);
 }
 private async perform(action:()=>Promise<void>,resume=false){
  if(this.state.busy)return;
  if(this.state.pending&&!resume||this.state.unknownAdmission){this.publish({error:this.state.unknownAdmission?'Read outcome is unknown. Restart the app after stopping any live run before opening more recordings.':'A read is pending. Check read status before another operation.'});return;}
  this.publish({busy:true,error:null});try{await action();}catch(e){this.publish({error:String(e)});}finally{this.publish({busy:false});}
 }
 private async release(){if(this.state.inspection){await this.invoke('close_virtual_recording_inspection',{inspectionId:this.state.inspection});this.publish({inspection:null,page:null});}}
 async checkStatus(){const job=this.state.job;if(!this.request||!job)return;await this.perform(()=>this.poll(job),true);}
 async discover(){await this.perform(async()=>{await this.release();await this.admit({kind:'discover'},'discover_virtual_recordings');});}
 async open(id:string){if(!this.state.catalog.some(r=>r.id===id))return;await this.perform(async()=>{await this.release();this.publish({selected:id,page:null,history:[],offset:'1'});await this.admit({kind:'open'},'open_virtual_catalog_recording',{recordingId:id});});}
 async page(first:string,history:string[]){const {inspection,page}=this.state;if(!inspection||!page||!/^\d+$/.test(first))return;await this.perform(()=>this.admit({kind:'page',inspection,recording:page.recordingId,first,history},'read_virtual_recording',{inspectionId:inspection,firstSequence:first,limit:256}));}
 async close(){if(this.state.busy||this.state.pending)return false;await this.perform(()=>this.release());return !this.state.error;}
}
