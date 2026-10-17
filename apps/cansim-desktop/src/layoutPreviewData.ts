import type { ChartSeries } from "./chartModel";

export interface PreviewFrame {
  sequence: string; id: string; name: string; timeMs: number; payload: number[];
  actual?: number; target?: number;
}
// Small, deliberately authored design data, not a simulation execution or an
// imported HIL recording. Its bytes follow motor-target-v1 for useful inspection.
export const previewFrames: PreviewFrame[] = [];
for (let index = 0; index <= 24; index++) {
  const timeMs = index * 500;
  const target = timeMs < 3000 ? 250 : timeMs < 9000 ? 725 : 375;
  const actual = timeMs < 3000 ? Math.min(250, timeMs / 10)
    : timeMs < 9000 ? Math.min(725, 250 + (timeMs - 3000) / 10)
    : Math.max(375, 725 - (timeMs - 9000) / 10);
  const flags = 1 | (actual !== target ? 2 : 0) | (actual === 0 ? 4 : 0);
  previewFrames.push({ sequence: String(index * 2 + 1), id: "0x101", name: "MotorStatusClassic", timeMs,
    actual, target, payload: [actual & 255, actual >> 8, target & 255, target >> 8, flags, index, 100, 0] });
  if (index % 4 === 0) previewFrames.push({ sequence: String(index * 2 + 2), id: "0x102", name: "MotorHeartbeat",
    timeMs, payload: [1, index / 4] });
}
export const previewSeries: ChartSeries[] = [
  { id: "actual", label: "Actual position", unit: "ticks", colour: "var(--lp-signal-actual)", minimum: 0, maximum: 1000, interpolation: "step",
    samples: previewFrames.filter(frame => frame.actual !== undefined).map(frame => ({ timeMs: frame.timeMs, value: frame.actual!, rawSequence: frame.sequence, segment: "example" })) },
  { id: "target", label: "Target position", unit: "ticks", colour: "var(--lp-signal-target)", minimum: 0, maximum: 1000, interpolation: "step",
    samples: previewFrames.filter(frame => frame.target !== undefined).map(frame => ({ timeMs: frame.timeMs, value: frame.target!, rawSequence: frame.sequence, segment: "example" })) },
];
export const previewMessages = ["0x101", "0x102"].map(id => {
  const frames = previewFrames.filter(frame => frame.id === id);
  return { ...frames.at(-1)!, count: frames.length, periodMs: id === "0x101" ? 500 : 2000 };
});
export const hexPayload = (payload: number[]) => payload.map(byte => byte.toString(16).padStart(2, "0")).join(" ");
