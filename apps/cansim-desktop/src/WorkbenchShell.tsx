import type { ReactNode } from "react";
import { RecordingStorageSettings } from "./RecordingStorageSettings";
import "./workbench-shell.css";

export type Workspace = "hardware" | "bench" | "operate" | "analysis";
export type Appearance = "system" | "dark" | "light";

interface WorkbenchShellProps {
  workspace: Workspace;
  onWorkspaceChange: (workspace: Workspace) => void;
  appearance: Appearance;
  onAppearanceChange: (appearance: Appearance) => void;
  settingsOpen: boolean;
  onToggleSettings: () => void;
  physicalToolsVisited: boolean;
  chartsVisible: boolean;
  tracesVisible: boolean;
  onChartsVisibleChange: (visible: boolean) => void;
  onTracesVisibleChange: (visible: boolean) => void;
  onRestorePanes: () => void;
  toolbar: ReactNode;
  virtualToolbarRef: (element: HTMLDivElement | null) => void;
  children: ReactNode;
}

const workspaces: { id: Workspace; label: string }[] = [
  { id: "hardware", label: "Hardware" },
  { id: "bench", label: "Bench" },
  { id: "operate", label: "Operate" },
  { id: "analysis", label: "Analysis" },
];

// Local outline symbols keep this trial dependency-free. Labels, not the
// symbols or tooltips, carry the accessible navigation meaning.
function ActivityIcon({ kind }: { kind: Workspace | "settings" }) {
  const symbols = {
    hardware: <><rect x="6" y="4" width="12" height="16" rx="2"/><path d="M9 1v3m6-3v3M9 20v3m6-3v3M1 9h5m-5 6h5m12-6h5m-5 6h5"/></>,
    bench: <><rect x="8" y="2" width="8" height="6"/><rect x="2" y="16" width="7" height="6"/><rect x="15" y="16" width="7" height="6"/><path d="M12 8v4M5 16v-4h14v4"/></>,
    operate: <><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M8 7v10m8-10v10M5 11h6m2 3h6"/></>,
    analysis: <><path d="M3 3v18h18M6 16l4-5 4 2 6-7"/></>,
    settings: <><path d="M3 6h18M3 12h18M3 18h18"/><rect x="7" y="4" width="3" height="4"/><rect x="15" y="10" width="3" height="4"/><rect x="9" y="16" width="3" height="4"/></>,
  };
  return <svg className="wb-activity-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true">{symbols[kind]}</svg>;
}

// This component owns only presentation. It cannot open a device, infer a
// session's readiness, or grant authority from a workspace/theme selection.
export function WorkbenchShell(props: WorkbenchShellProps) {
  return <div className="workbench-shell" data-theme={props.appearance}
    data-show-charts={props.chartsVisible} data-show-traces={props.tracesVisible}>
    <header className="wb-titlebar">
      <span className="wb-brand">Cansim</span>
      <nav className="wb-menu-bar" aria-label="Application menu">
        {/* Native disclosure + checkboxes: no fake ARIA menu keyboard model. */}
        <details className="wb-view-menu" onKeyDown={event => {
          if (event.key === "Escape") {
            event.currentTarget.open = false;
            event.currentTarget.querySelector("summary")?.focus();
          }
        }}>
          <summary>View</summary>
          <div className="wb-view-options">
            <span>Observation panes</span>
            <label><input type="checkbox" aria-label="Signal charts" checked={props.chartsVisible}
              onChange={event => props.onChartsVisibleChange(event.target.checked)}/>Signal charts</label>
            <label><input type="checkbox" aria-label="Raw traces" checked={props.tracesVisible}
              onChange={event => props.onTracesVisibleChange(event.target.checked)}/>Raw traces (frames + events)</label>
            <label><input type="checkbox" aria-label="Live node monitor" checked={false} disabled/>Live node monitor</label>
            <small>Node monitoring is not implemented yet.</small>
            <button type="button" onClick={props.onRestorePanes}>Restore observation panes</button>
            <small>Visibility only. Sessions keep running.</small>
          </div>
        </details>
      </nav>
      <span className="wb-project">Cansim workbench / example project</span>
    </header>
    <div className="wb-body">
      <nav className="wb-activity-bar" aria-label="Workspaces">
        {workspaces.map(workspace => <button key={workspace.id} type="button"
          aria-label={workspace.label} title={workspace.label}
          aria-pressed={!props.settingsOpen && workspace.id === props.workspace}
          onClick={() => props.onWorkspaceChange(workspace.id)}>
          <ActivityIcon kind={workspace.id}/><span>{workspace.label}</span></button>)}
        <button className="wb-settings-entry" type="button" aria-label="Settings" title="Settings"
          aria-controls="wb-settings" aria-expanded={props.settingsOpen} onClick={props.onToggleSettings}>
          <ActivityIcon kind="settings"/><span>Settings</span></button>
      </nav>
    <div className="wb-document">
    <section className="wb-context-toolbar" aria-label="Workspace toolbar" hidden={props.settingsOpen || props.workspace === "bench"}>
      {props.toolbar}
    </section>
    {/* This slot stays outside hidden workspace documents so a virtual Stop and
        unresolved status remain reachable while another workspace is shown. */}
    <div className="wb-virtual-toolbar-slot" ref={props.virtualToolbarRef} />
    {props.physicalToolsVisited && <aside className="wb-session-note">
      ESP tools stay open across workspaces. Check Operate for connection and authority state.
    </aside>}
    {(!props.chartsVisible || !props.tracesVisible) && !props.settingsOpen && <p className="wb-views-note">
      Hidden observation panes: {[!props.chartsVisible && "charts", !props.tracesVisible && "raw traces"].filter(Boolean).join(", ")}. Restore them in View.
    </p>}
      {/* Settings replaces the visible document, not its component tree.
          Conditional rendering here would run session-owning effect cleanup. */}
      <section id="wb-settings" className="wb-settings" aria-label="Application settings" hidden={!props.settingsOpen}>
        <header><h1>Settings</h1><button type="button" onClick={props.onToggleSettings}>Back to workspace</button></header>
        <div className="wb-settings-content">
          <label className="wb-appearance">Appearance
            <select aria-label="Appearance" value={props.appearance} onChange={event => {
              const value = event.target.value;
              if (value === "system" || value === "light" || value === "dark") props.onAppearanceChange(value);
            }}>
              <option value="system">System</option>
              <option value="dark">Dark</option>
              <option value="light">Light</option>
            </select>
          </label>
          <p>Application appearance only. Adapter settings belong in Hardware.</p>
          <RecordingStorageSettings active={props.settingsOpen}/>
        </div>
      </section>
      <main className="wb-content" hidden={props.settingsOpen}>{props.children}</main>
    </div>
    </div>
    <footer className="wb-statusbar">
      <span>Development workbench</span>
      <span>Switching views does not stop sessions</span>
    </footer>
  </div>;
}

export function BenchPlaceholder() {
  return <section className="wb-empty-workspace" aria-label="Bench setup">
    <header><h1>Bench setup</h1></header>
    <div className="wb-empty-content">
      <h2>Bench editing is not implemented here yet</h2>
      <p>This workspace will contain logical buses, real and simulated ECUs, communication definitions and rest-bus models.</p>
      <p>No configuration is applied by opening this workspace.</p>
    </div>
  </section>;
}
