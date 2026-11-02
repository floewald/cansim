import type { Snapshot } from '../VirtualMotorWorkspace';
import type { VirtualWorkspaceJob } from '../VirtualWorkspaceRecordings';

export type Action = {kind:'input';inputId:string;value:number} | {kind: 'start' | 'stop' | 'saveRecording' | 'newRun'} | {kind: 'advance'; deltaMs: number} | {kind: 'target'; actionId: string};
type Invoke = <T>(command: string, args?: Record<string, unknown>) => Promise<T>;
export interface SessionState { snapshot: Snapshot | null; initialized: boolean; busy: boolean; uncertain: boolean; error: string | null; job: VirtualWorkspaceJob | null; }
const sameRun = (a: Snapshot, b: Snapshot) => a.instanceId === b.instanceId && a.sessionRef === b.sessionRef && a.token === b.token;

/** One passive observer/controller above every docked view. Layout cannot own
 * the engine, retry a command, or acknowledge an uncertain reply. */
export class WorkbenchSession {
  state: SessionState = {snapshot: null, initialized: false, busy: false, uncertain: false, error: null, job: null};
  private listeners = new Set<() => void>();
  private epoch = 0;
  private reading = false;
  constructor(private invoke: Invoke) {}
  subscribe = (listener: () => void) => { this.listeners.add(listener); return () => { this.listeners.delete(listener); }; };
  getSnapshot = () => this.state;
  private publish(patch: Partial<SessionState>) { this.state = {...this.state, ...patch}; this.listeners.forEach(listener => listener()); }
  private accept(next: Snapshot, expected?: Snapshot, replacement = false) {
    if (!next.instanceId || !next.sessionRef || !/^[1-9]\d*$/.test(next.revision) || !/^[1-9]\d*$/.test(next.token)) throw Error('Invalid workspace identity. Refresh to inspect the current run.');
    if (expected && (next.instanceId !== expected.instanceId || (!replacement && !sameRun(next, expected)))) throw Error('The reply belongs to another run. Refresh before continuing.');
    const old = this.state.snapshot;
    if (old?.instanceId === next.instanceId && BigInt(next.revision) < BigInt(old.revision)) return;
    const changed = !!old && !sameRun(old, next);
    this.publish({snapshot: next, initialized: true, job: next.job ?? (changed ? null : this.state.job)});
  }
  can(kind: Action['kind']) {
    const {snapshot: s, initialized, busy, uncertain, job} = this.state;
    if (!initialized || busy || uncertain || job?.state === 'running' || s?.job?.state === 'running') return false;
    if (kind === 'stop') return s?.phase === 'running';
    if (s?.fault || s?.recording?.state === 'failed') return false;
    if (kind === 'start') return !s || (s.phase === 'ready' && !s.recording);
    if (kind === 'advance') return s?.phase === 'running' && BigInt(s.virtualTimeNs) <= 59_900_000_000n;
    if (kind === 'target' || kind === 'input') return s?.phase === 'running' && s.admittedCommands < 256;
    if (kind === 'saveRecording') return !!s?.recording && ['stopped', 'completed'].includes(s.phase) && s.recording.state === 'stopped';
    return !!s && ['stopped', 'completed'].includes(s.phase) && (!s.recording || ['saved', 'discarded'].includes(s.recording.state));
  }
  canLoad() {
    const {snapshot:s,initialized,busy,uncertain,job}=this.state;
    return initialized && !busy && !uncertain && job?.state !== 'running' && s?.job?.state !== 'running'
      && (!s || s.phase === 'ready' || this.can('newRun')) && (!s?.recording || ['saved','discarded'].includes(s.recording.state));
  }
  async loadProject(document:string) {
    if(!this.canLoad())return false;
    this.epoch++; this.publish({busy:true});
    try {
      const previous=this.state.snapshot;
      const next=await this.invoke<Snapshot>('load_servo_workbench_virtual',{document,expectedRevision:previous?.revision ?? '0'});
      this.accept(next,previous ?? undefined,true);
      if(next.phase!=='ready'||next.recording)throw Error('Loaded project is not ready');
      this.publish({job:null});return true;
    } catch(error){this.publish({uncertain:true,error:String(error)});return false;}
    finally{this.publish({busy:false});}
  }
  async refresh(recover = false) {
    if (this.state.busy || this.reading) return;
    this.reading = true;
    const epoch = this.epoch;
    const previousJob = this.state.job;
    const previousRun = this.state.snapshot;
    try {
      const next = await this.invoke<Snapshot>('get_virtual_motor_workspace', {token: null});
      if (epoch !== this.epoch) return;
      this.accept(next);
      const job = next.job ?? (previousJob?.state === 'running' && previousRun && sameRun(previousRun, next)
        && previousJob.id.startsWith(`${next.instanceId}:job:`) ? previousJob : null);
      this.publish({job});
      // A quarantined owner may publish an already-failed job. Observing it
      // directly is just as terminal as seeing a running job become failed.
      if (job?.state === 'failed') throw Error(job.error ?? 'Workspace operation failed.');
      if (job?.state === 'running') {
        const result = await this.invoke<VirtualWorkspaceJob>('get_virtual_workspace_job', {jobId: job.id});
        if (epoch !== this.epoch) return;
        if (result.id !== job.id) throw Error('Job reply belongs to another operation.');
        this.publish({job: result});
        if (result.state === 'failed') throw Error(result.error ?? 'Workspace operation failed.');
      }
      if (recover) this.publish({uncertain: false, error: null});
    } catch (error) {
      if (epoch !== this.epoch) return;
      if (!this.state.snapshot && ['no virtual workspace is open', 'Error: no virtual workspace is open'].includes(String(error))) {
        this.publish({initialized: true, ...(recover ? {uncertain: false, error: null} : {})});
      } else this.publish({initialized: true, uncertain: true, error: String(error)});
    } finally { this.reading = false; }
  }
  async control(action: Action) {
    if (!this.can(action.kind)) return;
    if (action.kind === 'advance' && action.deltaMs !== 100) return;
    if (action.kind === 'target' && !this.state.snapshot?.actions.some(item => item.id === action.actionId)) return;
    if (action.kind === 'input' && !this.state.snapshot?.panel?.widgets.some(w => w.kind === 'targetInput' && w.inputId === action.inputId && Number.isInteger(action.value) && action.value >= w.minimum && action.value <= w.maximum && (action.value-w.minimum)%w.step === 0)) return;
    this.epoch++;
    this.publish({busy: true});
    try {
      if (!this.state.snapshot && action.kind === 'start') {
        const loaded = await this.invoke<Snapshot>('load_virtual_servo_example', {expectedRevision: '0'});
        this.accept(loaded);
        if (loaded.phase !== 'ready' || loaded.recording) throw Error('The workspace is not ready to start.');
      }
      const expected = this.state.snapshot!;
      const next = await this.invoke<Snapshot>('control_virtual_motor_workspace', {token: expected.token, expectedRevision: expected.revision, action});
      this.accept(next, expected, action.kind === 'newRun');
      if (next.job?.state === 'failed') throw Error(next.job.error ?? 'Workspace operation failed.');
    } catch (error) { this.publish({uncertain: true, error: String(error)}); }
    finally { this.publish({busy: false}); }
  }
}
