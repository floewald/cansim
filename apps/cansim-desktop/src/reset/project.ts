export type Widget = {kind:'target_input';label:string;input_id:string;minimum:number;maximum:number;step:number;initial:number} | {kind:'gauge';label:string;source:string;minimum:number;maximum:number} | {kind:'button';label:string;action_id:string} | {kind:'value'|'indicator';label:string;source:string};
export interface Gateway {provider:string;endpoint:string;channel:number;nominal_bitrate_bps:number;}
export interface BenchProject {
  version:1;kind:'servo-workbench';name:string;network:string;controller:string;ecu:string;gateway:Gateway|null;virtual_cycle_ms:number|null;
  placement:{id:'controller'|'gateway'|'ecu';x:number;y:number}[];
  workspace:{version:2;profile:'motor-target-v1';mode:'virtual';name:string;status_period_ms:number;actions:{id:string;target_ticks:number}[];panel:{title:string;widgets:Widget[]}};
}
export type Invoke = <T>(command:string,args?:Record<string,unknown>)=>Promise<T>;
interface ProjectState {draft:BenchProject; baseline:string|null; savedId:string|null; sourceFolder:string|null; busy:boolean; error:string|null;}
const encode=(p:BenchProject)=>JSON.stringify(p);
export interface ImportPreview {baseDocument:string;document:string;physicalIssue:string|null;}
/** Inert drafts are separate from immutable run inputs. Saving never opens a source. */
export class ProjectStore {
  private listeners=new Set<()=>void>();
  state:ProjectState;
  constructor(private invoke:Invoke, initial:BenchProject){this.state={draft:structuredClone(initial),baseline:null,savedId:null,sourceFolder:null,busy:false,error:null};}
  subscribe=(fn:()=>void)=>{this.listeners.add(fn);return()=>{this.listeners.delete(fn);};};
  getSnapshot=()=>this.state;
  private publish(patch:Partial<ProjectState>){this.state={...this.state,...patch};this.listeners.forEach(fn=>fn());}
  private sourceFor(id:string):string|null {try{const value=JSON.parse(localStorage.getItem('cansim.reset.sources')??'{}')[id];return typeof value==='string'&&value.length<=4096?value:null;}catch{return null;}}
  private rememberSource(id:string,path:string|null){try{const previous=JSON.parse(localStorage.getItem('cansim.reset.sources')??'{}');const entries=Object.entries(previous).filter(([key,value])=>key!==id&&typeof value==='string').slice(-127);localStorage.setItem('cansim.reset.sources',JSON.stringify(Object.fromEntries([...entries,[id,path]])));}catch{this.publish({error:'The source-folder link could not be saved on this computer.'});}}
  linkSourceFolder(path:string|null){this.publish({sourceFolder:path});if(this.state.savedId)this.rememberSource(this.state.savedId,path);}
  get dirty(){return encode(this.state.draft)!==this.state.baseline;}
  edit(change:(draft:BenchProject)=>void){if(this.state.busy)return;const draft=structuredClone(this.state.draft);change(draft);this.publish({draft,error:null});}
  reset(initial:BenchProject){if(!this.state.busy)this.publish({draft:structuredClone(initial),baseline:null,savedId:null,sourceFolder:null,error:null});}
  async prepare(draft=this.state.draft){return this.invoke<{document:string;physicalIssue:string|null}>('prepare_servo_workbench',{document:encode(draft)});}
  async previewImport(workspaceDocument:string):Promise<ImportPreview|null>{
    if(this.state.busy)return null;
    const baseDocument=encode(this.state.draft);this.publish({busy:true,error:null});
    try {const prepared=await this.invoke<{document:string;physicalIssue:string|null}>('prepare_servo_workbench',{document:baseDocument,workspaceDocument});return {...prepared,baseDocument};}
    catch(e){this.publish({error:String(e)});return null;}finally{this.publish({busy:false});}
  }
  applyImport(preview:ImportPreview){
    if(this.state.busy)return false;
    if(encode(this.state.draft)!==preview.baseDocument){this.publish({error:'The draft changed. Select the generated file again to review a fresh import.'});return false;}
    // Only the preview's native-validated document is applied; the saved version
    // and frozen run input remain untouched until separate Save/Start operations.
    this.publish({draft:JSON.parse(preview.document),error:null});return true;
  }
  async commit(draft:BenchProject){if(this.state.busy)return false;this.publish({busy:true,error:null});try{const p=await this.prepare(draft);this.publish({draft:JSON.parse(p.document)});return true;}catch(e){this.publish({error:String(e)});return false;}finally{this.publish({busy:false});}}
  async save(){if(this.state.busy)return;this.publish({busy:true,error:null});try{const p=await this.invoke<{id:string;document:string}>('save_servo_workbench',{document:encode(this.state.draft)});const draft=JSON.parse(p.document);this.publish({draft,savedId:p.id,baseline:encode(draft)});if(this.state.sourceFolder)this.rememberSource(p.id,this.state.sourceFolder);}catch(e){this.publish({error:String(e)});}finally{this.publish({busy:false});}}
  async open(id:string){if(this.state.busy)return false;this.publish({busy:true,error:null});try{const p=await this.invoke<{id:string;document:string}>('open_servo_workbench',{id});if(p.id!==id)throw Error('Project reply belongs to another selection');const draft=JSON.parse(p.document);this.publish({draft,savedId:id,baseline:encode(draft),sourceFolder:this.sourceFor(id)});return true;}catch(e){this.publish({error:String(e)});return false;}finally{this.publish({busy:false});}}
}
export function reorderWidget(project:BenchProject,from:number,to:number){const widgets=project.workspace.panel.widgets;if(!Number.isInteger(from)||!Number.isInteger(to)||from<0||to<0||from>=widgets.length||to>=widgets.length)return;const [widget]=widgets.splice(from,1);widgets.splice(to,0,widget);}
