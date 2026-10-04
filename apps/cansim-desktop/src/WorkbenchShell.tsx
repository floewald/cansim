import type { ReactNode } from "react";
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
  toolbar: ReactNode;
  children: ReactNode;
}

const workspaces: { id: Workspace; label: string }[] = [
  { id: "hardware", label: "Hardware" },
  { id: "bench", label: "Bench" },
  { id: "operate", label: "Operate" },
  { id: "analysis", label: "Analysis" },
];

// This component owns only presentation. It cannot open a device, infer a
// session's readiness, or grant authority from a workspace/theme selection.
export function WorkbenchShell(props: WorkbenchShellProps) {
  return <div className="workbench-shell" data-theme={props.appearance}>
    <header className="wb-titlebar">
      <span className="wb-brand">Cansim</span>
      <span className="wb-project">Development fixtures</span>
    </header>
    <nav className="wb-workspaces" aria-label="Workspaces">
      {workspaces.map(workspace => <button key={workspace.id} type="button"
        aria-pressed={!props.settingsOpen && workspace.id === props.workspace}
        onClick={() => props.onWorkspaceChange(workspace.id)}>{workspace.label}</button>)}
      <button className="wb-settings-entry" type="button" aria-controls="wb-settings"
        aria-expanded={props.settingsOpen} onClick={props.onToggleSettings}>Settings</button>
    </nav>
    <section className="wb-context-toolbar" aria-label="Workspace toolbar" hidden={props.settingsOpen}>
      {props.toolbar}
    </section>
    {props.physicalToolsVisited && <aside className="wb-session-note">
      ESP tools stay open across workspaces. Check Operate for connection and authority state.
    </aside>}
    <div className="wb-body">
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
        </div>
      </section>
      <main className="wb-content" hidden={props.settingsOpen}>{props.children}</main>
    </div>
    <footer className="wb-statusbar">
      <span>Development workbench</span>
      <span>Switching views does not stop sessions</span>
    </footer>
  </div>;
}

export function WorkspacePlaceholder({ workspace }: { workspace: "hardware" | "bench" }) {
  const hardware = workspace === "hardware";
  return <section className="wb-empty-workspace" aria-label={hardware ? "Hardware settings" : "Bench setup"}>
    <header><h1>{hardware ? "Hardware settings" : "Bench setup"}</h1></header>
    <div className="wb-empty-content">
      <h2>{hardware ? "Adapter configuration is not implemented here yet" : "Bench editing is not implemented here yet"}</h2>
      <p>{hardware
        ? "This workspace will contain adapters, physical channels, capabilities and bitrates. The existing ESP connection tools remain in Operate."
        : "This workspace will contain logical buses, real and simulated ECUs, communication definitions and rest-bus models."}</p>
      <p>No configuration is applied by opening this workspace.</p>
    </div>
  </section>;
}
