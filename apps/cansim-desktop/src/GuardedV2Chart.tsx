import { EngineeringChart } from "./EngineeringChart";
import { guardedV2Series } from "./guardedV2ChartModel";
import type { PhysicalBenchSample } from "./physicalChartModel";

interface Props {
  samples: readonly PhysicalBenchSample[]; originUs: string | null;
  selectedSequence: string | null; onSelect: (sequence: string) => void;
  interrupted: boolean;
}
export function GuardedV2Chart({samples, originUs, selectedSequence, onSelect, interrupted}: Props) {
  return <section data-view-pane="chart" aria-label="Guarded-v2 received motor chart">
    <h3>Received motor observations</h3>
    <p className="signal-source">motor-target-v1 fixture decoding · not measured shaft feedback or command acknowledgement. Markers are received observations; dashed step lines are assumed hold between them.</p>
    {interrupted && <p className="warning">Observation interrupted or source closed — retained samples are historical.</p>}
    {samples.length === 0 && <p>No valid motor status observations in this retained display page.</p>}
    <EngineeringChart series={guardedV2Series(samples, originUs)} selectedSequence={selectedSequence} onSelect={onSelect}
      sourceLabel={`Guarded-v2 source · Ready device origin ${originUs ?? "unavailable"} µs · bounded display, not full recording`}
      timeLabel="Capture-relative device time (ms)" legendLabel="Last retained observation · no live-freshness claim" defaultFollowing/>
  </section>;
}
