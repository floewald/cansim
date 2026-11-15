import type {Invoke} from './project';
export interface ScenarioReport {scenario_sha256:string;definition_sha256:string;scenario_id:string;verdict:string;execution_error:string|null;time_ms:number;completed_operations:number;observations:unknown[];checks:{id:string;verdict:string;actual:number;expected:number}[]}
/** Editing invalidates prior evidence; an explicit run uses exactly one frozen document. */
export class ScenarioEditor {
 state:{document:string;busy:boolean;error:string|null;report:ScenarioReport|null;status:string|null}={document:'',busy:false,error:null,report:null,status:null};
 private listeners=new Set<()=>void>();
 constructor(private invoke:Invoke){}
 subscribe=(f:()=>void)=>{this.listeners.add(f);return()=>{this.listeners.delete(f);};};getSnapshot=()=>this.state;
 private publish(p:Partial<typeof this.state>){this.state={...this.state,...p};this.listeners.forEach(f=>f());}
 edit(document:string){if(!this.state.busy)this.publish({document,report:null,status:null,error:null});}
 async action(kind:'validate'|'run'|'open'|'save'){
  if(this.state.busy)return;const document=this.state.document;
  this.publish({busy:true,error:null,status:null,...(kind==='run'?{report:null}:{})});
  try{
   if(kind==='open'){const value=await this.invoke<string|null>('open_configured_scenario');if(value!==null)this.publish({document:value,report:null});}
   else if(kind==='save'){const saved=await this.invoke<boolean>('save_configured_scenario',{document});this.publish({status:saved?'Scenario saved':null});}
   else if(kind==='validate'){await this.invoke('validate_configured_scenario',{document});this.publish({status:'Scenario valid'});}
   else{const expected=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(document)))).map(b=>b.toString(16).padStart(2,'0')).join('');const report=await this.invoke<ScenarioReport>('run_configured_scenario',{document});if(report.scenario_sha256!==expected||!['pass','fail','inconclusive'].includes(report.verdict))throw Error('Invalid scenario result');this.publish({report});}
  }catch(e){this.publish({error:String(e)});}finally{this.publish({busy:false});}
 }
}
