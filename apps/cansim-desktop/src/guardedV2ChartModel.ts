import type { ChartSeries } from "./chartModel";
import type { PhysicalBenchSample } from "./physicalChartModel";

function clock(text: string | null): bigint | null {
  if (text === null || !/^(0|[1-9]\d*)$/.test(text)) return null;
  const value = BigInt(text);
  return value <= 0xffffffffffffffffn ? value : null;
}
// Presentation of application-decoded observations only. The fixed Ready
// origin outlives rolling display pages; eviction must never reset the x axis.
export function guardedV2Series(samples: readonly PhysicalBenchSample[], originUs: string | null): ChartSeries[] {
  const origin = clock(originUs);
  const series: ChartSeries[] = [
    {id: "actual", label: "Observed fixture position", unit: "ticks", colour: "var(--wb-signal-actual)", minimum: 0, maximum: 1000, interpolation: "step", samples: []},
    {id: "target", label: "Observed fixture target", unit: "ticks", colour: "var(--wb-signal-target)", minimum: 0, maximum: 1000, interpolation: "step", samples: []},
  ];
  for (const sample of samples) {
    const at = clock(sample.deviceTimeUs);
    const delta = at !== null && origin !== null ? at - origin : null;
    const timeMs = delta !== null && delta >= 0n && delta <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(delta) / 1000 : NaN;
    const point = {timeMs, rawSequence: sample.rawSequence, segment: sample.segment, evidenceLabel: `Device time ${sample.deviceTimeUs} µs`};
    series[0].samples.push({...point, value: sample.actualPositionTicks});
    series[1].samples.push({...point, value: sample.targetPositionTicks});
  }
  return series;
}
