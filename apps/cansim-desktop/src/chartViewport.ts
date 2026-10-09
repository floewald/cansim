import type { ChartSeries } from "./chartModel";

export interface ChartWindow { startMs: number; endMs: number; }
export interface ChartViewportState {
  mode: "fit" | "follow" | "paused";
  windowMs: number;
  frozen: ChartWindow | null;
}

export function initialChartViewport(following: boolean): ChartViewportState {
  return { mode: following ? "follow" : "fit", windowMs: 10000, frozen: null };
}

export function chartEndMs(series: readonly ChartSeries[]): number {
  let end = 1;
  for (const signal of series) for (const sample of signal.samples) {
    if (Number.isFinite(sample.timeMs) && sample.timeMs >= 0) end = Math.max(end, sample.timeMs);
  }
  return end;
}

export function chartWindow(state: ChartViewportState, endMs: number): ChartWindow {
  if (state.mode === "paused" && state.frozen) return state.frozen;
  const latest = Number.isFinite(endMs) ? Math.max(1, endMs) : 1;
  if (state.mode === "fit") return { startMs: 0, endMs: latest };
  const duration = Number.isFinite(state.windowMs) && state.windowMs > 0 ? state.windowMs : 10000;
  const end = Math.max(duration, latest);
  return { startMs: Math.max(0, end - duration), endMs: end };
}

export function pauseChart(state: ChartViewportState, endMs: number): ChartViewportState {
  // Freeze coordinates, not a copy of source data. Intake/recording belong
  // inward and must not be affected by this presentation-only state change.
  return { ...state, mode: "paused", frozen: chartWindow(state, endMs) };
}

function navigationBounds(state: ChartViewportState, endMs: number) {
  const window = chartWindow(state, endMs);
  const width = window.endMs - window.startMs;
  if (!Number.isFinite(window.startMs) || window.startMs < 0 || !Number.isFinite(width) || width <= 0) return null;
  // The startup follow width may exceed loaded history. Blank space is a view
  // allowance, not an observation, freshness result or retention guarantee.
  const latest = Number.isFinite(endMs) ? Math.max(1, endMs) : 1;
  const followWidth = Number.isFinite(state.windowMs) && state.windowMs > 0 ? state.windowMs : 10000;
  return { window, width, extent: Math.max(latest, followWidth, width) };
}

export function panChart(state: ChartViewportState, endMs: number, fraction: number): ChartViewportState {
  const bounds = navigationBounds(state, endMs);
  if (!bounds || !Number.isFinite(fraction)) return state;
  const startMs = Math.max(0, Math.min(bounds.extent - bounds.width,
    bounds.window.startMs + bounds.width * fraction));
  return { ...state, mode: "paused", frozen: { startMs, endMs: startMs + bounds.width } };
}

export function zoomChart(state: ChartViewportState, endMs: number, factor: number, anchor = 0.5): ChartViewportState {
  const bounds = navigationBounds(state, endMs);
  if (!bounds || !Number.isFinite(factor) || factor <= 0 || !Number.isFinite(anchor) || anchor < 0 || anchor > 1) return state;
  const width = Math.max(1, Math.min(bounds.extent, bounds.width * factor));
  const anchorTime = bounds.window.startMs + bounds.width * anchor;
  const startMs = Math.max(0, Math.min(bounds.extent - width, anchorTime - width * anchor));
  // Navigation freezes coordinates exactly like Pause. Source samples keep
  // arriving; explicit Resume is the only action that returns to following.
  return { ...state, mode: "paused", frozen: { startMs, endMs: startMs + width } };
}
