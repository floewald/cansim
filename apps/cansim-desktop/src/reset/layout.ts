import type { DockviewApi, SerializedDockview } from 'dockview-react';

export const titles = {controls: 'Panel', signals: 'Signals', nodes: 'Nodes'};
export type PaneId = keyof typeof titles;
export function restoreLayout(api: DockviewApi) {
  api.clear();
  api.addPanel({id: 'signals', component: 'signals', title: titles.signals, minimumWidth: 320});
  api.addPanel({id: 'controls', component: 'controls', title: titles.controls, renderer: 'always', position: {referencePanel: 'signals', direction: 'left'}, initialWidth: 300, minimumWidth: 190});
  api.addPanel({id: 'nodes', component: 'nodes', title: titles.nodes, position: {referencePanel: 'signals', direction: 'below'}, initialHeight: 210, minimumHeight: 160});
}

/** Preferences contain presentation only. Never restore popup URLs, component
 * names, source identities, arbitrary params, or unbounded tree structures. */
export function parseDockLayout(raw: string | null): SerializedDockview | null {
  try {
    if (!raw || raw.length > 12000) return null;
    const v = JSON.parse(raw);
    if (v.version !== 1 || !v.layout || v.layout.floatingGroups?.length || v.layout.popoutGroups?.length || v.layout.edgeGroups) return null;
    const {grid, panels} = v.layout;
    if (!grid || !panels || !['HORIZONTAL', 'VERTICAL'].includes(grid.orientation)) return null;
    if (![grid.width, grid.height].every(n => Number.isFinite(n) && n > 0 && n <= 20000)) return null;
    const ids = Object.keys(panels);
    if (ids.length > 3 || ids.some(id => !Object.hasOwn(titles, id) || panels[id].id !== id || panels[id].contentComponent !== id || panels[id].params || panels[id].tabComponent && panels[id].tabComponent !== 'props.defaultTabComponent')) return null;
    const seen: string[] = [], groups: string[] = [];
    function node(n: {type: string; data: unknown; size?: number}, depth = 0): boolean {
      if (!n || depth > 6 || (n.size !== undefined && (!Number.isFinite(n.size) || n.size < 0 || n.size > 20000))) return false;
      if (n.type === 'branch') return Array.isArray(n.data) && n.data.length <= 3 && n.data.every(child => node(child, depth + 1));
      if (n.type !== 'leaf' || !n.data || typeof n.data !== 'object') return false;
      const group = n.data as {id: string; views: string[]; activeView?: string};
      if (typeof group.id !== 'string' || group.id.length > 80 || groups.includes(group.id) || !Array.isArray(group.views) || !group.views.length || group.views.length > 3) return false;
      groups.push(group.id);
      if (group.activeView && !group.views.includes(group.activeView)) return false;
      for (const id of group.views) { if (!ids.includes(id) || seen.includes(id)) return false; seen.push(id); }
      return true;
    }
    if (!node(grid.root) || seen.length !== ids.length) return null;
    // Only the fixed registry can be instantiated. The library serializes its
    // registered default tab name; omit it so our current default is reapplied.
    return {grid, panels: Object.fromEntries(ids.map(id => [id, {id, contentComponent: id, title: titles[id as PaneId], ...(id === 'controls' ? {renderer: 'always'} : {})}]))} as SerializedDockview;
  } catch { return null; }
}
