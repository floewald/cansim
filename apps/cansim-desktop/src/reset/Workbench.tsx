import { createContext, useContext, useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Button, Dialog, DialogBody, DialogContent, DialogSurface, DialogTitle, DialogActions, FluentProvider, Menu, MenuTrigger, MenuPopover, MenuList, MenuItem, MenuDivider, Select, Field, RadioGroup, Radio, Tooltip, webDarkTheme, webLightTheme } from '@fluentui/react-components';
import { DockviewReact, themeDark, themeLight, type DockviewApi } from 'dockview-react';
import { invoke } from '../desktopBridge';
import { WorkbenchSession, type SessionState } from './session';
import { projectNodes, projectSignals } from './projection';
import { SignalPlot } from './SignalPlot';
import { parseDockLayout, restoreLayout, titles, type PaneId } from './layout';
import 'dockview-react/dist/styles/dockview.css';
import './workbench.css';

interface ViewContext {
  state: SessionState; session: WorkbenchSession; selected: string | null; select: (sequence: string | null) => void;
  visible: Record<string, boolean>; visibility: (id: string, visible: boolean) => void;
}
const Views = createContext<ViewContext>(null!);
const ms = (ns: string) => Number(BigInt(ns)) / 1e6;
const value = (n: number | null | undefined) => n ?? '—';
function Icon({kind}: {kind: 'play' | 'stop' | 'step' | 'save' | 'settings' | 'layout'}) {
  const paths = {play: <path d="m5 3 9 6-9 6Z"/>, stop: <rect x="4" y="4" width="10" height="10"/>, step: <><path d="m4 3 8 6-8 6Z"/><path d="M14 3v12"/></>,
    save: <><path d="M3 2h10l3 3v11H2V2Z"/><path d="M5 2v5h7V2M5 16v-6h8v6"/></>, settings: <><path d="M3 4h12M3 9h12M3 14h12"/><path d="M6 2v4M12 7v4M7 12v4"/></>, layout: <><rect x="2" y="2" width="14" height="14"/><path d="M7 2v14M7 10h9"/></>};
  return <svg className="reset-icon" viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden="true">{paths[kind]}</svg>;
}
function Controls() {
  const {state, session} = useContext(Views); const s = state.snapshot;
  const [action, setAction] = useState('');
  const selected = s?.actions.find(item => item.id === action)
    ?? s?.actions.find(item => item.targetTicks === s.requestedTargetTicks) ?? s?.actions[0];
  return <section className="reset-controls">
    <div className="reset-control-caption">CONTROLLER → MOTOR ECU</div>
    <Field label="Target" hint="Fixture ticks · 0–1000">
      <Select aria-label="Target preset" value={selected?.id ?? ''} disabled={!s || !session.can('target')} onChange={(_,data) => setAction(data.value)}>
        {!s && <option value="">Start to load controls</option>}
        {s?.actions.map(item => <option key={item.id} value={item.id}>{item.targetTicks} ticks · {item.id}</option>)}
      </Select>
    </Field>
    <Button className="reset-apply" appearance="secondary" disabled={!selected || !session.can('target')} onClick={() => selected && void session.control({kind:'target', actionId:selected.id})}>Apply target</Button>
    <dl className="reset-readouts"><div><dt>Requested</dt><dd>{value(s?.requestedTargetTicks)} <small>ticks</small></dd></div><div><dt>Reported</dt><dd>{value(s?.latestStatus?.targetTicks)} <small>ticks</small></dd></div></dl>
    <div className="reset-model-readout"><span>Model position</span><strong>{value(s?.latestStatus?.actualTicks)}<small> ticks</small></strong><progress max="1000" value={s?.latestStatus?.actualTicks ?? 0} aria-label="Simulated model position"/></div>
    <p className="reset-control-note">Virtual model. Step advances time by 100 ms.</p>
  </section>;
}
function Signals() {
  const {state, selected, select, visible, visibility} = useContext(Views);
  return <SignalPlot series={projectSignals(state.snapshot)} visible={visible} onVisibility={visibility} selected={selected} onSelect={select}/>;
}
function Nodes() {
  const {state, select} = useContext(Views);
  return <section className="reset-nodes"><table aria-label="Latest node values"><thead><tr><th>Node</th><th>Role</th><th>Target <small>ticks</small></th><th>Position <small>ticks</small></th><th>Sample time</th><th>Frame</th></tr></thead><tbody>
    {projectNodes(state.snapshot).map(node => <tr key={node.id} data-node-id={node.id}><th scope="row"><span className="reset-node-symbol">{node.id === 'controller' ? '▣' : '◇'}</span>{node.name}</th><td>{node.role}</td><td>{value(node.target)}</td><td>{value(node.position)}</td><td>{node.atMs === null ? '—' : `${node.atMs} ms`}</td><td>{node.raw ? <button className="reset-link" aria-label={`Inspect frame ${node.raw}`} onClick={() => select(node.raw)}>#{node.raw}</button> : '—'}</td></tr>)}
  </tbody></table><div className="reset-table-caption">Configured participants · latest values{state.snapshot?.phase !== 'running' ? ' · retained' : ''}</div></section>;
}
const components = {controls: Controls, signals: Signals, nodes: Nodes};
const session = new WorkbenchSession(invoke);
function stored(key: string) {try{return localStorage.getItem(key);}catch{return null;}}

export function Workbench() {
  const state = useSyncExternalStore(session.subscribe, session.getSnapshot);
  const [appearance, setAppearance] = useState(stored('cansim.reset.theme') === 'dark' ? 'dark' : 'light');
  const [settings, setSettings] = useState(false);
  const [selected, select] = useState<string | null>(null);
  const [visible, setVisible] = useState<Record<string, boolean>>({});
  const dock = useRef<DockviewApi | null>(null);
  const disposals = useRef<(() => void)[]>([]);
  const [layoutNotice, setLayoutNotice] = useState<string | null>(null);
  useEffect(() => {
    void session.refresh(); const timer = window.setInterval(() => void session.refresh(), 500);
    return () => {window.clearInterval(timer); disposals.current.forEach(dispose => dispose());};
  }, []);
  const report = state.snapshot;
  useEffect(() => select(null), [report?.instanceId, report?.sessionRef]);
  const jobActive = state.job?.state === 'running' || report?.job?.state === 'running';
  const fault = state.error ?? report?.fault ?? report?.recording?.failure;
  const phase = state.uncertain ? 'Needs attention' : state.busy || jobActive ? 'Working…' : report?.phase === 'running' ? 'Running · stepped' : report?.phase === 'stopped' ? 'Stopped' : report?.phase === 'completed' ? 'Completed' : 'Ready';
  const raw = report?.observations.find(item => item.sequence === selected);
  const dark = appearance === 'dark';
  const theme = {...(dark ? webDarkTheme : webLightTheme), borderRadiusMedium:'3px', borderRadiusSmall:'2px', fontFamilyBase:'-apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif'};
  function showPane(id: PaneId) {
    const api = dock.current; if (!api) return;
    const existing = api.getPanel(id);
    if (existing) {existing.api.setActive();return;}
    api.addPanel({id, component:id, title:titles[id], ...(id === 'controls' ? {renderer:'always' as const} : {})});
  }
  // Fluent copies provider classes into portal roots. Keep full-window layout
  // on a child, otherwise empty menu portals cover the app with an opaque layer.
  return <FluentProvider theme={theme} className={dark ? 'reset-dark' : 'reset-light'}><div className="reset-app">
    <header className="reset-title"><strong>CANSIM</strong><span className="reset-title-divider"/><span>Virtual motor bench</span><span className="reset-experiment">UI TRACER</span></header>
    <nav className="reset-commandbar" aria-label="Measurement commands">
      <Tooltip content="Start the virtual workspace" relationship="description"><Button appearance="primary" icon={<Icon kind="play"/>} disabled={!session.can('start')} onClick={() => void session.control({kind:'start'})}>Start</Button></Tooltip>
      <Tooltip content="Advance virtual time by 100 ms" relationship="description"><Button icon={<Icon kind="step"/>} disabled={!session.can('advance')} onClick={() => void session.control({kind:'advance',deltaMs:100})}>Step</Button></Tooltip>
      <Button icon={<Icon kind="stop"/>} disabled={!session.can('stop')} onClick={() => void session.control({kind:'stop'})}>Stop</Button>
      <span className="reset-command-divider"/>
      <Button appearance="subtle" icon={<Icon kind="save"/>} disabled={!session.can('saveRecording')} onClick={() => void session.control({kind:'saveRecording'})}>Save</Button>
      <Menu><MenuTrigger disableButtonEnhancement><Button appearance="subtle">Run ▾</Button></MenuTrigger><MenuPopover><MenuList>
        <MenuItem disabled={!session.can('newRun')} onClick={() => void session.control({kind:'newRun'})}>New run</MenuItem>
        <MenuItem disabled={state.busy} onClick={() => void session.refresh(true)}>Refresh state</MenuItem>
      </MenuList></MenuPopover></Menu>
      <span className="reset-toolbar-spacer"/><span className="reset-source"><span/> Virtual CAN</span>
      <Menu><MenuTrigger disableButtonEnhancement><Button appearance="subtle" icon={<Icon kind="layout"/>}>View ▾</Button></MenuTrigger><MenuPopover><MenuList>
        {(Object.keys(titles) as PaneId[]).map(id => <MenuItem key={id} onClick={() => showPane(id)}>{titles[id]}</MenuItem>)}<MenuDivider/>
        <MenuItem onClick={() => {if(dock.current) restoreLayout(dock.current);}}>Restore layout</MenuItem>
      </MenuList></MenuPopover></Menu>
      <Tooltip content="Settings" relationship="label"><Button appearance="subtle" icon={<Icon kind="settings"/>} aria-label="Settings" onClick={() => setSettings(true)}/></Tooltip>
    </nav>
    {fault && <div className="reset-alert" role="alert"><strong>Attention</strong><span>{fault}</span><Button size="small" disabled={state.busy} onClick={() => void session.refresh(true)}>Refresh state</Button></div>}
    {layoutNotice && <div className="reset-layout-notice">{layoutNotice}<button onClick={() => setLayoutNotice(null)}>Dismiss</button></div>}
    <main className="reset-workarea"><Views.Provider value={{state,session,selected,select,visible,visibility:(id,shown) => setVisible(current=>({...current,[id]:shown}))}}>
      <DockviewReact components={components} theme={dark ? themeDark : themeLight} disableFloatingGroups onReady={({api}) => {
        dock.current=api;
        const raw = stored('cansim.reset.layout'); const saved = parseDockLayout(raw);
        try {if(saved) api.fromJSON(saved); else {restoreLayout(api); if(raw) setLayoutNotice('Saved layout could not be restored. Default layout loaded.');}}
        catch {restoreLayout(api); setLayoutNotice('Saved layout could not be restored. Default layout loaded.');}
        const subscription = api.onDidLayoutChange(() => {try{localStorage.setItem('cansim.reset.layout',JSON.stringify({version:1,layout:api.toJSON()}));}catch{setLayoutNotice('Layout could not be saved on this computer.');}});
        disposals.current.push(()=>subscription.dispose());
      }}/>
    </Views.Provider></main>
    {selected && <aside className="reset-inspector" aria-label="Selected frame"><strong>Frame #{selected}</strong>{raw ? <><span>{ms(raw.atNs)} ms</span><span>CAN 0x{raw.identifier.toString(16).toUpperCase()}</span><code>{raw.data.map(byte=>byte.toString(16).padStart(2,'0').toUpperCase()).join(' ')}</code></> : <span>Outside the retained raw window</span>}<Button appearance="subtle" size="small" aria-label="Close frame inspector" onClick={() => select(null)}>×</Button></aside>}
    <footer className="reset-status"><span className={fault ? 'reset-state fault' : 'reset-state'}><i/>{phase}</span><span>{report ? `${(ms(report.virtualTimeNs)/1000).toFixed(1)} s virtual` : 'No run'}</span><span>{report?.recording ? `Recording ${report.recording.state === 'recording' ? 'in progress' : report.recording.state === 'stopped' ? 'unsaved' : report.recording.state}` : 'Recording on Start'}</span><span className="reset-status-right" title={report ? `${report.instanceId} · ${report.sessionRef} · revision ${report.revision}` : 'Separate virtual-only process'}>{report ? `Run ${report.token}` : 'Virtual only'} · Hardware disconnected</span></footer>
    <Dialog open={settings} onOpenChange={(_,data)=>setSettings(data.open)}><DialogSurface><DialogBody><DialogTitle>Settings</DialogTitle><DialogContent>
      <section className="reset-settings-section"><h3>Appearance</h3><RadioGroup value={appearance} onChange={(_,data)=>{setAppearance(data.value);try{localStorage.setItem('cansim.reset.theme',data.value);}catch{/* Optional preference. */}}} layout="horizontal"><Radio value="light" label="Light"/><Radio value="dark" label="Dark"/></RadioGroup></section>
      <section className="reset-settings-section"><h3>Workspace</h3><p>Pane layout is saved on this computer.</p><Button onClick={()=>{if(dock.current)restoreLayout(dock.current);}}>Restore layout</Button></section>
    </DialogContent><DialogActions><Button appearance="primary" onClick={()=>setSettings(false)}>Done</Button></DialogActions></DialogBody></DialogSurface></Dialog>
  </div></FluentProvider>;
}
