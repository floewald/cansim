export type Pane = 'panel' | 'graphics' | 'trace';
export interface DockLayout { version: 1; order: Pane[]; sizes: Record<Pane, number>; }
const panes: Pane[] = ['panel', 'graphics', 'trace'];
export function defaultLayout(): DockLayout { return {version: 1, order: ['graphics', 'panel', 'trace'], sizes: {panel: 200, graphics: 560, trace: 400}}; }
export function parseLayout(raw: string | null): DockLayout {
  try {
    if (raw && raw.length > 2048) return defaultLayout();
    const value = JSON.parse(raw ?? 'null');
    if (!value || Object.keys(value).sort().join() !== 'order,sizes,version' || value.version !== 1 ||
        !Array.isArray(value.order) || value.order.length !== 3 || new Set(value.order).size !== 3 ||
        !value.order.every((p: Pane) => panes.includes(p)) || !value.sizes ||
        Object.keys(value.sizes).sort().join() !== 'graphics,panel,trace' ||
        !panes.every(p => Number.isInteger(value.sizes[p]) && value.sizes[p] >= 200 && value.sizes[p] <= 1200)) return defaultLayout();
    return value;
  } catch { return defaultLayout(); }
}
export function movePane(layout: DockLayout, pane: string, before: string): DockLayout {
  if (!panes.includes(pane as Pane) || !panes.includes(before as Pane) || pane === before) return layout;
  const order = layout.order.filter(p => p !== pane); order.splice(order.indexOf(before as Pane), 0, pane as Pane);
  return {...layout, order};
}
export function resizePane(layout: DockLayout, pane: string, size: number): DockLayout {
  if (!panes.includes(pane as Pane) || !Number.isInteger(size) || size < 200 || size > 1200) return layout;
  return {...layout, sizes: {...layout.sizes, [pane]: size}};
}
