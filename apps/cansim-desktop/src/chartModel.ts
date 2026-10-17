import type { ChartWindow } from "./chartViewport";

export interface ChartSample { timeMs: number; value: number; rawSequence: string; segment: string; evidenceLabel?: string; }
export interface ChartSeries {
  id: string; label: string; unit: string; colour: string; minimum: number; maximum: number;
  interpolation: "step" | "linear"; samples: ChartSample[]; defaultVisible?: boolean; group?: string;
}
export interface ChartPoint extends ChartSample { x: number; y: number; outOfRange: boolean; }
export function buildLane(series: ChartSeries, width: number, endMs?: number, window?: ChartWindow) {
  const points: ChartPoint[] = []; const paths: string[] = []; let rejected = 0;
  if (!Number.isFinite(series.minimum) || !Number.isFinite(series.maximum)
    || series.maximum <= series.minimum || !Number.isFinite(width) || width <= 70) return { points, paths, rejected: series.samples.length };
  const start = window?.startMs ?? 0;
  const end = window?.endMs ?? Math.max(1, endMs ?? 0, ...series.samples.map(sample => Number.isFinite(sample.timeMs) ? sample.timeMs : 0));
  if (!Number.isFinite(start) || start < 0 || !Number.isFinite(end) || end <= start) return { points, paths, rejected: series.samples.length };
  let previous: ChartPoint | undefined; let path = "";
  const finish = () => { if (path) paths.push(path); path = ""; previous = undefined; };
  for (const sample of series.samples) {
    if (!Number.isFinite(sample.timeMs) || sample.timeMs < 0 || !Number.isFinite(sample.value)) { rejected++; finish(); continue; }
    const point = { ...sample, x: 56 + (sample.timeMs - start) / (end - start) * (width - 70),
      y: 110 - (Math.min(series.maximum, Math.max(series.minimum, sample.value)) - series.minimum) / (series.maximum - series.minimum) * 86,
      outOfRange: sample.value < series.minimum || sample.value > series.maximum };
    // A connector expresses a display assumption, not a received sample.
    // Never carry that assumption across explicit loss segments or time resets.
    if (previous && (sample.segment !== previous.segment || sample.timeMs < previous.timeMs)) finish();
    path += previous ? (series.interpolation === "step" ? ` H${point.x} V${point.y}` : ` L${point.x},${point.y}`) : `M${point.x},${point.y}`;
    // Keep connector context outside the viewport so SVG clipping preserves
    // step/linear assumptions at the edge. Only actual in-window observations
    // become markers; no synthetic boundary sample is created.
    if (sample.timeMs >= start && sample.timeMs <= end) points.push(point);
    previous = point;
  }
  finish(); return { points, paths, rejected };
}
