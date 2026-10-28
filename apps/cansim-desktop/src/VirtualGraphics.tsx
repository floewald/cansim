import { EngineeringChart } from './EngineeringChart';
import type { ChartSeries } from './chartModel';
import type { Snapshot } from './VirtualMotorWorkspace';

export function VirtualGraphics({report, selectedRaw, onSelect}: {report: Snapshot; selectedRaw: string | null; onSelect: (raw: string) => void}) {
  const samples = report.cyclicCommand?.statusSamples ?? (report.latestStatus ? [report.latestStatus] : []);
  return <>
    <details className="virtual-source"><summary>Virtual run #{report.token} · revision {report.revision}</summary><p>Source: {report.instanceId} · {report.sessionRef} · virtual time</p></details>
    {report.cyclicCommand && <p>{report.cyclicCommand.transmittedCommands} cyclic command frames. Actions stage input; they are not sent-frame receipts.</p>}
    {!report.cyclicCommand && <p>Latest received status only; no history is inferred.</p>}
    <EngineeringChart compactLegend overlaySharedScale key={`virtual:${report.sessionRef}`} series={([['actualTicks', 'Reported model position', 'var(--wb-signal-actual)'], ['targetTicks', 'Reported target', 'var(--wb-signal-target)']] as const).map(([field, label, colour]): ChartSeries => ({
      id: field, label, colour, unit: 'ticks', minimum: 0, maximum: 1000, interpolation: 'step',
      samples: samples.map(sample => ({timeMs: Number(BigInt(sample.atNs)) / 1_000_000, value: sample[field], rawSequence: sample.rawSequence, segment: report.sessionRef})),
    }))} selectedSequence={selectedRaw} onSelect={onSelect} sourceLabel="Virtual ECU-reported status · bounded raw window · no hardware" timeLabel="Virtual time (ms)" />
    <p className="virtual-chart-scroll-hint">In a narrow pane, scroll the signal lanes horizontally to inspect the full time axis.</p>
  </>;
}
