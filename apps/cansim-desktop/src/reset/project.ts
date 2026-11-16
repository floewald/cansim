export type Widget = {kind:'target_input';label:string;input_id:string;minimum:number;maximum:number;step:number;initial:number} | {kind:'gauge';label:string;source:string;minimum:number;maximum:number} | {kind:'button';label:string;action_id:string} | {kind:'value'|'indicator';label:string;source:string};
export interface Gateway {provider:string;endpoint:string;channel:number;nominal_bitrate_bps:number;}
export type NodeBehavior = {kind:"on_demand"}|{kind:"periodic";period_ms:number}|{kind:"receive"|"receive_fd";trigger_can_id:number}|{kind:"monitor"}|{kind:"authenticated_receive";trigger_can_id:number};
export interface BenchNode {id:string;name:string;message:{can_id:number;data:number[];fd?:{bit_rate_switch:boolean;error_state_indicator:boolean}}|null;behavior?:NodeBehavior;}
export interface Placement {id:string;x:number;y:number;}
export type BenchProject = ({version:1;nodes?:never} | {version:2|3;nodes:BenchNode[];can_mode?:never} | {version:4;nodes:BenchNode[];can_mode:'classic'|'fd'}) & {
  kind:'servo-workbench';name:string;network:string;controller:string;ecu:string;gateway:Gateway|null;virtual_cycle_ms:number|null;
  placement:Placement[];
  workspace:{version:2;profile:'motor-target-v1';mode:'virtual';name:string;status_period_ms:number;actions:{id:string;target_ticks:number}[];panel:{title:string;widgets:Widget[]}};
}
export interface BenchNetworkCheck {
  ownership:'isolated_bench_check'; network:string; clock:'session_virtual_nanoseconds';
  observations:{sequence:string;at_ns:string;network_id:string;source_participant:string;source_port:string;frame:{identifier:number;dlc:number;data:number[]}}[];
  deliveries:{network_id:string;participant_id:string;port_id:string;received_frames:number}[];
}
export type Invoke = <T>(command:string,args?:Record<string,unknown>)=>Promise<T>;
export interface PortableSources {panelSource:string;benchSource:string;panelDocument:string;benchSha256:string;panelSha256:string;panelDefinitionSha256:string;}
interface ProjectState {checkingNetwork:boolean; networkCheck:BenchNetworkCheck|null; draft:BenchProject; baseline:string|null; savedId:string|null; sourceFolder:string|null; portableToken:string|null; portableSources:PortableSources|null; busy:boolean; error:string|null;}
const encode=(p:BenchProject)=>JSON.stringify(p);
export interface ImportPreview {epoch:number;baseDocument:string;document:string;physicalIssue:string|null;sources?:PortableSources;}
/** Inert drafts are separate from immutable run inputs. Saving never opens a source. */
export class ProjectStore {
  private listeners=new Set<()=>void>();
  private runLocked=false;
  private runEpoch=0;
  state:ProjectState;
  constructor(private invoke:Invoke, initial:BenchProject){this.state={checkingNetwork:false,networkCheck:null,draft:structuredClone(initial),baseline:null,savedId:null,sourceFolder:null,portableToken:null,portableSources:null,busy:false,error:null};}
  subscribe=(fn:()=>void)=>{this.listeners.add(fn);return()=>{this.listeners.delete(fn);};};
  getSnapshot=()=>this.state;
  private publish(patch:Partial<ProjectState>){
    // A receipt belongs to exactly one draft. Clear it before a new operation
    // starts, including operations that ultimately fail validation.
    const networkCheck = patch.draft || patch.busy === true ? null : this.state.networkCheck;
    const oldToken=this.state.portableToken;
    this.state={...this.state,networkCheck,...(patch.draft && encode(patch.draft)!==encode(this.state.draft) ? {portableToken:null} : {}),...patch};
    if(oldToken !== this.state.portableToken && !patch.portableSources) this.state={...this.state,portableSources:null};
    if(oldToken && oldToken!==this.state.portableToken)void this.releasePortableToken(oldToken);
    this.listeners.forEach(fn=>fn());
  }
  setRunLock(locked:boolean){
    if(locked===this.runLocked)return;
    this.runLocked=locked;
    if(locked){this.runEpoch++;this.clearNetworkCheck();}
  }
  private get blocked(){return this.runLocked||this.state.busy;}
  get authoringEpoch(){return this.runEpoch;}
  clearNetworkCheck(){if(this.state.networkCheck)this.publish({networkCheck:null});}
  async checkNetwork(){
    if(this.blocked)return;
    const epoch=this.runEpoch;
    this.publish({busy:true,checkingNetwork:true,error:null});
    try {
      const networkCheck=await this.invoke<BenchNetworkCheck>('check_servo_bench_network',{document:encode(this.state.draft)});
      if(epoch===this.runEpoch)this.publish({networkCheck});
    } catch(e){this.publish({error:String(e)});}
    finally{this.publish({busy:false,checkingNetwork:false});}
  }
  private sourceFor(id:string):string|null {try{const value=JSON.parse(localStorage.getItem('cansim.reset.sources')??'{}')[id];return typeof value==='string'&&value.length<=4096?value:null;}catch{return null;}}
  private rememberSource(id:string,path:string|null){try{const previous=JSON.parse(localStorage.getItem('cansim.reset.sources')??'{}');const entries=Object.entries(previous).filter(([key,value])=>key!==id&&typeof value==='string').slice(-127);localStorage.setItem('cansim.reset.sources',JSON.stringify(Object.fromEntries([...entries,[id,path]])));}catch{this.publish({error:'The source-folder link could not be saved on this computer.'});}}
  linkSourceFolder(path:string|null,epoch=this.runEpoch,draft=this.state.draft){
    if(this.blocked||epoch!==this.runEpoch||draft!==this.state.draft)return false;
    this.publish({sourceFolder:path});if(this.state.savedId)this.rememberSource(this.state.savedId,path);return true;
  }
  get dirty(){return encode(this.state.draft)!==this.state.baseline;}
  edit(change:(draft:BenchProject)=>void){if(this.blocked)return;const draft=structuredClone(this.state.draft);change(draft);this.publish({draft,error:null});}
  reset(initial:BenchProject){if(!this.blocked)this.publish({draft:structuredClone(initial),baseline:null,savedId:null,sourceFolder:null,portableToken:null,error:null});}
  async prepare(draft=this.state.draft){return this.invoke<{document:string;physicalIssue:string|null}>('prepare_servo_workbench',{document:encode(draft)});}
  async previewImport(workspaceDocument:string):Promise<ImportPreview|null>{
    if(this.blocked)return null;
    const epoch=this.runEpoch,baseDocument=encode(this.state.draft);
    this.publish({busy:true,error:null});
    try {
      const prepared=await this.invoke<{document:string;physicalIssue:string|null}>('prepare_servo_workbench',{document:baseDocument,workspaceDocument});
      if(epoch!==this.runEpoch)throw Error('Editing paused during validation. Select the generated file again.');
      return {...prepared,baseDocument,epoch};
    }
    catch(e){this.publish({error:String(e)});return null;}finally{this.publish({busy:false});}
  }
  private async releasePortableToken(token:string){try{await this.invoke('release_portable_project',{bindingToken:token});}catch{/* Best effort: a failed bridge cannot be assumed to have released it. */}}
  discardPortablePreview(token:string){if(token!==this.state.portableToken)void this.releasePortableToken(token);}
  async previewPortable(path:string|null):Promise<(ImportPreview & {arxmlSha256:string;panelSha256:string;bindingToken:string;panelDefinitionSha256:string;sources:PortableSources;panel:{title:string;control_label:string;control_node:string;value_label:string;message:string;signal:string}})|null>{
    if(this.blocked)return null;
    const epoch=this.runEpoch,baseDocument=encode(this.state.draft);
    this.publish({busy:true,error:null});
    try {
      const result=await this.invoke<{document:string;arxmlSha256:string;panelSha256:string;bindingToken:string;panelDefinitionSha256:string;sources:PortableSources;panel:{title:string;control_label:string;control_node:string;value_label:string;message:string;signal:string}}>('preview_portable_project',{path});
      if(epoch!==this.runEpoch||baseDocument!==encode(this.state.draft)){
        this.discardPortablePreview(result.bindingToken);
        throw Error('The draft changed while validating. Preview the folder again.');
      }
      return {...result,baseDocument,epoch,physicalIssue:null};
    } catch(e){this.publish({error:String(e)});return null;}finally{this.publish({busy:false});}
  }
  applyImport(preview:ImportPreview){
    if(this.blocked)return false;
    if(this.runEpoch!==preview.epoch||encode(this.state.draft)!==preview.baseDocument){if('bindingToken' in preview && typeof preview.bindingToken==='string')this.discardPortablePreview(preview.bindingToken);this.publish({error:'The draft changed. Select the generated file again to review a fresh import.'});return false;}
    // Only the preview's native-validated document is applied; the saved version
    // and frozen run input remain untouched until separate Save/Start operations.
    this.publish({draft:JSON.parse(preview.document),portableToken:'bindingToken' in preview && typeof preview.bindingToken==='string'?preview.bindingToken:null,portableSources:preview.sources??null,error:null});return true;
  }
  async commit(draft:BenchProject){
    if(this.blocked)return false;
    const epoch=this.runEpoch;
    this.publish({busy:true,error:null});
    try {
      const p=await this.prepare(draft);
      if(epoch!==this.runEpoch)throw Error('Editing paused during validation. Apply the change when editing resumes.');
      this.publish({draft:JSON.parse(p.document)});return true;
    } catch(e){this.publish({error:String(e)});return false;}
    finally{this.publish({busy:false});}
  }
  async save(){
    if(this.blocked)return;
    const epoch=this.runEpoch;
    this.publish({busy:true,error:null});
    try {
      const p=await this.invoke<{id:string;document:string}>('save_servo_workbench',{document:encode(this.state.draft)});
      if(epoch!==this.runEpoch)throw Error('Editing paused during save. The saved version is available in Open project.');
      const draft=JSON.parse(p.document);
      this.publish({draft,savedId:p.id,baseline:encode(draft)});
      if(this.state.sourceFolder)this.rememberSource(p.id,this.state.sourceFolder);
    } catch(e){this.publish({error:String(e)});}
    finally{this.publish({busy:false});}
  }
  async open(id:string){
    if(this.blocked)return false;
    const epoch=this.runEpoch;
    this.publish({busy:true,error:null});
    try {
      const p=await this.invoke<{id:string;document:string}>('open_servo_workbench',{id});
      if(epoch!==this.runEpoch)throw Error('Editing paused while opening the project. Select the project again.');
      if(p.id!==id)throw Error('Project reply belongs to another selection');
      const draft=JSON.parse(p.document);
      this.publish({draft,savedId:id,baseline:encode(draft),sourceFolder:this.sourceFor(id),portableToken:null});
      return true;
    } catch(e){this.publish({error:String(e)});return false;}
    finally{this.publish({busy:false});}
  }
}
export function reorderWidget(project:BenchProject,from:number,to:number){const widgets=project.workspace.panel.widgets;if(!Number.isInteger(from)||!Number.isInteger(to)||from<0||to<0||from>=widgets.length||to>=widgets.length)return;const [widget]=widgets.splice(from,1);widgets.splice(to,0,widget);}
