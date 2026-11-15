import type {Invoke} from './project';
import type {ConfiguredReport} from './configuredSession';
export interface ArchiveResult {recording_id?:string;document?:string;session_id?:string;state?:ConfiguredReport;recordings?:{id:string;verified:boolean}[];truncated?:boolean}
export interface ArchiveJob {id:string;kind:string;phase:'running'|'complete'|'failed';result:ArchiveResult|null;error:string|null}
export class ConfiguredArchives {
  state:{job:ArchiveJob|null;busy:boolean;uncertain:boolean;error:string|null;rows:{id:string;verified:boolean}[];opened:ArchiveResult|null;truncated:boolean}={job:null,busy:false,uncertain:false,error:null,rows:[],opened:null,truncated:false};
  private listeners=new Set<()=>void>();
  constructor(private invoke:Invoke){}
  subscribe=(fn:()=>void)=>{this.listeners.add(fn);return()=>{this.listeners.delete(fn);};};
  getSnapshot=()=>this.state;
  private publish(patch:Partial<typeof this.state>){this.state={...this.state,...patch};this.listeners.forEach(f=>f());}
  private accept(job:ArchiveJob,expected?:string){
    if(!job?.id||!['running','complete','failed'].includes(job.phase)||(expected&&job.id!==expected))throw Error('Recording job identity mismatch; inspect state.');
    this.publish({job});
    if(job.phase==='failed')this.publish({error:job.error??'Recording operation failed'});
    if(job.phase==='complete'&&job.result){
      if(job.kind==='list')this.publish({rows:job.result.recordings??[],truncated:!!job.result.truncated});
      if(job.kind==='open')this.publish({opened:job.result});
    }
  }
  async request(command:string,args?:Record<string,unknown>){
    if(this.state.busy||this.state.uncertain||this.state.job?.phase==='running')return;
    this.publish({busy:true,error:null,...(command==='open_configured_recording'?{opened:null}:{})});
    try{this.accept(await this.invoke<ArchiveJob>(command,args));}
    catch(e){this.publish({uncertain:true,error:String(e)});}
    finally{this.publish({busy:false});}
  }
  list=()=>this.request('list_configured_recordings');
  open=(recordingId:string)=>this.request('open_configured_recording',{recordingId});
  save=(report:ConfiguredReport)=>this.request('save_configured_recording',{scope:report.scope,sessionId:report.session_id});
  async poll(){
    const job=this.state.job;if(this.state.busy||!job||job.phase!=='running')return;
    this.publish({busy:true});
    try{this.accept(await this.invoke<ArchiveJob>('configured_recording_job',{jobId:job.id}),job.id);}
    catch(e){this.publish({error:String(e)});}
    finally{this.publish({busy:false});}
  }
  async recover(){
    if(this.state.busy)return;this.publish({busy:true});
    try{const current=await this.invoke<{recording_job:ArchiveJob|null}>('inspect_configured_workspace');
      if(current.recording_job)this.accept(current.recording_job);
      this.publish({uncertain:false,error:null});
    }catch(e){this.publish({error:String(e)});}finally{this.publish({busy:false});}
  }
}
