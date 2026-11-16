import type {Invoke} from './project';

export interface ConfiguredObservation {
  sequence: number;
  time_ns: number;
  source: string;
  can_id: number;
  data: number[];
  frame_form?: 'classic_data'|'fd_data';
  dlc?: number;
  fd_flags?: {bit_rate_switch:boolean;error_state_indicator:boolean}|null;
}

export interface ConfiguredDecision {
  node_id: string;
  input_sequence: number;
  verdict: string;
  locked: boolean;
  last_accepted_sequence: number | null;
}

export interface BoundSignalSample {
  message: string;
  signal: string;
  raw_value: string;
  label: string | null;
  sequence: number;
  time_ns: number;
  source: string;
  arxml_sha256: string;
}

export interface ConfiguredScope {instance:string; revision:string}
export interface ConfiguredReport {
  session_id: string;
  scope: ConfiguredScope;
  project?: {panel?: {title:string; control_node:string; control_label:string; value_label:string; message:string; signal:string}; arxml_sha256: string; panel_source_sha256: string; signal_samples: BoundSignalSample[]};
  document_sha256: string;
  network: string;
  running: boolean;
  time_ms: number;
  observations: ConfiguredObservation[];
  receivers: {id: string; received: number}[];
  decisions: ConfiguredDecision[];
}

export interface ConfiguredState {
  sessionId: string | null;
  ownsDocument: boolean;
  report: ConfiguredReport | null;
  busy: boolean;
  uncertain: boolean;
  error: string | null;
}

type Operation = {kind:'send'; nodeId:string} | {kind:'advance'; deltaMs:number};
type Handle = {sessionId: string; active?: boolean; state: ConfiguredReport};

function checkReport(report: ConfiguredReport, digest?: string) {
  if (!/^[0-9a-f]{64}$/.test(report.document_sha256)
      || (digest && report.document_sha256 !== digest)) {
    throw Error('The measurement belongs to another project. Refresh its state.');
  }
}

/** The immutable native document digest and handle identify which controls can send.
 * A recovered foreign session can be inspected or stopped, never automatically replayed.
 */
export class ConfiguredSession {
  state: ConfiguredState = {
    sessionId: null, report: null, ownsDocument: false, busy: false, uncertain: false, error: null,
  };
  private epoch = 0;
  private polling = false;
  private listeners = new Set<()=>void>();
  constructor(private invoke: Invoke) {}

  subscribe = (fn:()=>void) => { this.listeners.add(fn); return () => { this.listeners.delete(fn); }; };
  getSnapshot = () => this.state;

  private publish(patch: Partial<ConfiguredState>) {
    this.state = {...this.state, ...patch};
    this.listeners.forEach(listener => listener());
  }

  async start(document: string, bindingToken?: string | null) {
    if (this.state.busy || this.state.sessionId || this.state.uncertain) return false;
    this.epoch++;
    this.publish({busy:true, ownsDocument:false, report:null, error:null});
    try {
      const inspected = await this.invoke<{scope:ConfiguredScope}>('inspect_configured_workspace');
      const result = await this.invoke<Handle>('start_configured_measurement', {scope:inspected.scope, document, bindingToken:bindingToken ?? null});
      checkReport(result.state);
      if (!result.sessionId || !result.state.running) throw Error('Invalid configured run reply');
      this.publish({sessionId:result.sessionId, ownsDocument:true, report:result.state});
      return true;
    } catch (error) {
      this.publish({uncertain:true, error:String(error)});
      return false;
    } finally { this.publish({busy:false}); }
  }

  async operate(operation: Operation) {
    const {sessionId, report, busy, uncertain, ownsDocument} = this.state;
    if (!sessionId || !ownsDocument || !report?.running || busy || uncertain) return;
    this.epoch++;
    this.publish({busy:true, error:null});
    try {
      const next = await this.invoke<ConfiguredReport>('operate_configured_measurement', {scope:report.scope, sessionId, operation});
      checkReport(next, report.document_sha256);
      this.publish({report:next});
    } catch (error) {
      this.publish({uncertain:true, error:String(error)});
    } finally { this.publish({busy:false}); }
  }

  async refresh(recover = true) {
    if (this.state.busy || this.polling) return;
    this.polling = true;
    const epoch = this.epoch;
    if (recover) this.publish({busy:true});
    try {
      const current = await this.invoke<Handle | null>('current_configured_measurement');
      if (epoch !== this.epoch) return;
      if (current) checkReport(current.state);
      // An explicit Stop leaves a useful final report. Passive polls must not
      // erase it just because the owner no longer has an active measurement.
      if (!current && !this.state.sessionId && !recover) return;
      const ownsDocument = !!current && this.state.ownsDocument
        && (current.sessionId === this.state.sessionId || (!current.state.running && current.state.scope.instance === this.state.report?.scope.instance && current.state.document_sha256 === this.state.report?.document_sha256))
        && current.state.document_sha256 === this.state.report?.document_sha256;
      this.publish({
        sessionId:current && (current.active ?? current.state.running) ? current.sessionId : null, report:current?.state ?? null,
        ownsDocument, uncertain:recover?false:this.state.uncertain, error:recover?null:this.state.error,
      });
    } catch (error) {
      if (epoch === this.epoch) this.publish({uncertain:true, error:String(error)});
    } finally { this.polling = false; if (recover) this.publish({busy:false}); }
  }

  async stop() {
    const {sessionId, report, busy} = this.state;
    if (!sessionId || busy) return;
    this.epoch++;
    this.publish({busy:true, error:null});
    try {
      const next = await this.invoke<ConfiguredReport>('stop_configured_measurement', {scope:report?.scope, sessionId});
      checkReport(next, report?.document_sha256);
      this.publish({report:next, sessionId:null, uncertain:false});
    } catch (error) {
      this.publish({uncertain:true, error:String(error)});
    } finally { this.publish({busy:false}); }
  }
}
