import type {Invoke} from './project';

export interface ConfiguredObservation {
  sequence: number;
  time_ns: number;
  source: string;
  can_id: number;
  data: number[];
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

export interface ConfiguredReport {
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
type Handle = {sessionId: string; state: ConfiguredReport};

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
    this.publish({busy:true, ownsDocument:false, report:null, error:null});
    try {
      const result = await this.invoke<Handle>('start_configured_measurement', {document, bindingToken:bindingToken ?? null});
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
    this.publish({busy:true, error:null});
    try {
      const next = await this.invoke<ConfiguredReport>('operate_configured_measurement', {sessionId, operation});
      checkReport(next, report.document_sha256);
      this.publish({report:next});
    } catch (error) {
      this.publish({uncertain:true, error:String(error)});
    } finally { this.publish({busy:false}); }
  }

  async refresh() {
    if (this.state.busy) return;
    this.publish({busy:true});
    try {
      const current = await this.invoke<Handle | null>('current_configured_measurement');
      if (current) checkReport(current.state);
      const ownsDocument = !!current && this.state.ownsDocument
        && current.sessionId === this.state.sessionId
        && current.state.document_sha256 === this.state.report?.document_sha256;
      this.publish({
        sessionId:current?.sessionId ?? null, report:current?.state ?? null,
        ownsDocument, uncertain:false, error:null,
      });
    } catch (error) {
      this.publish({uncertain:true, error:String(error)});
    } finally { this.publish({busy:false}); }
  }

  async stop() {
    const {sessionId, report, busy} = this.state;
    if (!sessionId || busy) return;
    this.publish({busy:true, error:null});
    try {
      const next = await this.invoke<ConfiguredReport>('stop_configured_measurement', {sessionId});
      checkReport(next, report?.document_sha256);
      this.publish({report:next, sessionId:null, uncertain:false});
    } catch (error) {
      this.publish({uncertain:true, error:String(error)});
    } finally { this.publish({busy:false}); }
  }
}
