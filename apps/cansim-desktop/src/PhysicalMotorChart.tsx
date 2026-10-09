import { EngineeringChart } from "./EngineeringChart";
import { physicalChartGroups, type PhysicalBenchSample } from "./physicalChartModel";

interface Props {
  samples: readonly PhysicalBenchSample[]; sourceLabel: string;
  selectedSequence: string | null; onSelect: (sequence: string) => void;
  interrupted?: boolean; exhausted?: boolean;
}
export function PhysicalMotorChart({ samples, sourceLabel, selectedSequence, onSelect, interrupted, exhausted }: Props) {
  const groups = physicalChartGroups(samples);
  return <div className="physical-motor-chart">
    <p className="signal-source">{sourceLabel} · motor-target-v1 fixture decoding, not DBC/ARXML or measured shaft feedback.</p>
    {interrupted && <p className="warning">Observation interrupted — retained samples are historical evidence, not recovered live tracking.</p>}
    {exhausted && <p className="warning">Retention exhausted — later facts were refused.</p>}
    {groups.length === 0 ? <p>No motor status observations retained.</p> : groups.map((group, index) => <section key={group.id} aria-label={`Retained continuity segment ${index + 1}`}>
      <h3>Continuity segment {index + 1}</h3>
      <p className="signal-source">Origin: {group.originUs ?? "unavailable"} µs device time. Segments are shown separately in append order; time between them is unknown.</p>
      <EngineeringChart series={group.series} selectedSequence={selectedSequence} onSelect={onSelect} defaultFollowing
        sourceLabel={sourceLabel} timeLabel="Segment-relative device time (ms)"
        legendLabel="Retained observations · no live-freshness claim"/>
    </section>)}
  </div>;
}
