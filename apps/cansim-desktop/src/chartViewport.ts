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
