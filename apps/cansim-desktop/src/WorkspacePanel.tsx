/** Plain native-projected widgets. Hosts own source identity and every gate. */
export type TargetInputWidget={kind:'targetInput';label:string;inputId:string;minimum:number;maximum:number;step:number;initial:number;value:number|null};
type Widget = TargetInputWidget | {kind:'gauge';label:string;source:string;minimum:number;maximum:number;value:number|null} | { kind: "button"; label: string; actionId: string }
  | { kind: "value"; label: string; source: string; value: number | null }
  | { kind: "indicator"; label: string; source: string; value: boolean };
export interface ProjectedWorkspacePanel { title: string; widgets: Widget[]; }

export function WorkspacePanel({ panel, targetEnabled, onAction }: {
  panel: ProjectedWorkspacePanel; targetEnabled: boolean; onAction: (actionId: string) => unknown;
}) {
  return <section aria-label="Defined workspace panel">
    <h4>{panel.title}</h4>
    <div className="filters">
      {panel.widgets.map((widget, index) => <div key={index}>
        {widget.kind === "button" ? <button aria-label={widget.label} disabled={!targetEnabled}
          onClick={() => { if (targetEnabled) return onAction(widget.actionId); }}>{widget.label}</button>
          : widget.kind === "targetInput" ? <dl><dt>{widget.label}</dt><dd>Use the fresh workbench or virtual input API to send this input.</dd></dl> : <dl data-source={widget.source}><dt>{widget.label}</dt><dd>{widget.kind === "indicator"
            ? (widget.value ? "Received (historical status)" : "No status received")
            : widget.value === null ? (widget.source === "motor.requested_target_ticks" ? "None" : "No status received") : `${widget.value} ticks`}</dd></dl>}
      </div>)}
    </div>
  </section>;
}
