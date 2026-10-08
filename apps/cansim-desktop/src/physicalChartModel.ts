import type { ChartSeries } from "./chartModel";

// These are already-decoded application DTOs, not bytes to decode in the UI.
export interface PhysicalBenchSample {
  rawSequence: string; segment: string; deviceTimeUs: string;
  actualPositionTicks: number; targetPositionTicks: number;
}
export interface PhysicalChartGroup { id: string; segment: string; originUs: string | null; series: ChartSeries[]; }

function deviceTime(value: string): bigint | null {
  if (!/^\d+$/.test(value)) return null;
  const parsed = BigInt(value);
  return parsed <= 0xffffffffffffffffn ? parsed : null;
}

export function physicalChartGroups(samples: readonly PhysicalBenchSample[]): PhysicalChartGroup[] {
  const groups: PhysicalChartGroup[] = [];
  let group: PhysicalChartGroup | undefined;
  let origin: bigint | null = null;
  let previous: bigint | null = null;
  for (const sample of samples) {
    const timestamp = deviceTime(sample.deviceTimeUs);
    // Loss/scope boundaries are owned by the application. Never collapse
    // reused segment IDs or draw an invented elapsed interval after a reset.
    if (!group || group.segment !== sample.segment || (timestamp !== null && previous !== null && timestamp < previous)) {
      group = { id: `${groups.length}:${sample.rawSequence}`, segment: sample.segment, originUs: null, series: [
        { id: "actual", label: "Observed fixture position", unit: "ticks", colour: "var(--wb-signal-actual)",
          minimum: 0, maximum: 1000, interpolation: "linear", samples: [] },
        { id: "target", label: "Observed fixture target", unit: "ticks", colour: "var(--wb-signal-target)",
          minimum: 0, maximum: 1000, interpolation: "step", samples: [] },
      ] };
      groups.push(group); origin = null; previous = null;
    }
    if (timestamp !== null && origin === null) { origin = timestamp; group.originUs = sample.deviceTimeUs; }
    const delta = timestamp !== null && origin !== null ? timestamp - origin : null;
    // BigInt subtraction preserves close observations at large absolute
    // clocks. Unrepresentable/invalid deltas stay invalid, never zero samples.
    const timeMs = delta !== null && delta <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(delta) / 1000 : NaN;
    const observation = { timeMs, rawSequence: sample.rawSequence, segment: sample.segment,
      evidenceLabel: `Device time ${sample.deviceTimeUs} µs` };
    group.series[0].samples.push({ ...observation, value: sample.actualPositionTicks });
    group.series[1].samples.push({ ...observation, value: sample.targetPositionTicks });
    if (timestamp !== null) previous = timestamp;
  }
  return groups;
}
