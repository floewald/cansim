import type {Invoke} from './project';
import type {ConfiguredReport} from './configuredSession';
export interface ArchiveResult {recording_id?:string;document?:string;session_id?:string;state?:ConfiguredReport;recordings?:{id:string;verified:boolean}[];truncated?:boolean}
export interface ArchiveJob {id:string;kind:string;phase:'running'|'complete'|'failed';result:ArchiveResult|null;error:string|null}
export interface HistoryDraft {source:string;canId:string;fromNs:string;toNs:string}
export interface HistoryQuery {job_id:string;filter:{source?:string;can_id?:number;from_ns?:string;to_ns?:string};offset:number;limit:number}
export interface HistoryPage {query:HistoryQuery;job_id:string;recording_id:string;rows:{sequence:string;time_ns:string;source:string;can_id:number;data:number[];frame_form?:'classic_data'|'fd_data';dlc?:number;fd_flags?:{bit_rate_switch:boolean;error_state_indicator:boolean}|null}[];retained:number;matched:number;next_offset:number;has_more:boolean}
const emptyHistory=():HistoryDraft=>({source:'',canId:'',fromNs:'',toNs:''});
function historyQuery(job_id:string,draft:HistoryDraft,offset:number):HistoryQuery {
 const filter:HistoryQuery['filter']={};
 if(draft.source.trim())filter.source=draft.source.trim();
 if(draft.canId.trim()){
  if(!/^(0x[0-9a-f]+|[0-9]+)$/i.test(draft.canId.trim()))throw Error('CAN ID must be decimal or 0x hexadecimal.');
  const id=Number(draft.canId);if(!Number.isInteger(id)||id>2047)throw Error('CAN ID must be a standard identifier, 0–0x7ff.');filter.can_id=id;
 }
 for(const [key,value] of [['from_ns',draft.fromNs],['to_ns',draft.toNs]] as const){
  const v=value.trim();if(!v)continue;
  if(!/^[0-9]{1,20}$/.test(v)||BigInt(v)>18446744073709551615n)throw Error('Time must be unsigned nanoseconds within u64 range.');filter[key]=v;
 }
 if(filter.from_ns&&filter.to_ns&&BigInt(filter.from_ns)>BigInt(filter.to_ns))throw Error('Time range starts after its end.');
 return {job_id,filter,offset,limit:128};
}
export class ConfiguredArchives {
  state:{job:ArchiveJob|null;busy:boolean;uncertain:boolean;error:string|null;rows:{id:string;verified:boolean}[];opened:ArchiveResult|null;truncated:boolean;openedJobId:string|null;historyDraft:HistoryDraft;history:HistoryPage|null;historyBusy:boolean;historyError:string|null}={openedJobId:null,historyDraft:emptyHistory(),history:null,historyBusy:false,historyError:null,job:null,busy:false,uncertain:false,error:null,rows:[],opened:null,truncated:false};
  private historyGeneration=0;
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
      if(job.kind==='open'){
        if(this.state.openedJobId!==job.id){this.historyGeneration++;this.publish({history:null,historyBusy:false,historyError:null,historyDraft:emptyHistory()});}
        this.publish({opened:job.result,openedJobId:job.id});
      }
    }
  }
  async request(command:string,args?:Record<string,unknown>){
    if(this.state.busy||this.state.uncertain||this.state.job?.phase==='running')return;
    if(command==='open_configured_recording'){this.historyGeneration++;this.publish({opened:null,openedJobId:null,history:null,historyBusy:false,historyError:null,historyDraft:emptyHistory()});}
    this.publish({busy:true,error:null});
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
  editHistory=(historyDraft:HistoryDraft)=>{
    // Filter edits and new selections invalidate in-flight read replies.
    this.historyGeneration++;this.publish({historyDraft,history:null,historyBusy:false,historyError:null});
  };
  async queryHistory(offset=0){
    const job=this.state.openedJobId,recording=this.state.opened?.recording_id;
    if(!job||!recording||this.state.historyBusy)return;
    const generation=++this.historyGeneration;
    this.publish({history:null,historyBusy:true,historyError:null});
    try{
      const query=historyQuery(job,this.state.historyDraft,offset);
      const result=await this.invoke<HistoryPage>('query_configured_recording',{query});
      if(generation!==this.historyGeneration)return;
      const q=result?.query;
      if(result.job_id!==job||result.recording_id!==recording||q?.job_id!==job||q.offset!==offset||q.limit!==query.limit||!q.filter||
          (['source','can_id','from_ns','to_ns'] as const).some(k=>q.filter[k]!==query.filter[k]))throw Error('Historical result identity mismatch. Reopen the recording.');
      this.publish({history:result});
    }catch(e){if(generation===this.historyGeneration)this.publish({historyError:String(e)});}
    finally{if(generation===this.historyGeneration)this.publish({historyBusy:false});}
  }

}
