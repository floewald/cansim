import type { Snapshot } from '../VirtualMotorWorkspace';
import type { ChartSeries } from '../chartModel';

export function projectSignals(report: Snapshot | null): ChartSeries[] {
  // Preserve the existing native projection; a cached latest value whose raw
  // observation was evicted is never promoted into a new chart sample.
  const samples = (report?.statusSamples ?? report?.cyclicCommand?.statusSamples ?? []).filter(sample =>
    report?.observations.some(raw => raw.sequence === sample.rawSequence && raw.atNs === sample.atNs && raw.identifier === 0x101));
  return ([['actualTicks', 'Model position', 'var(--signal-position)'], ['targetTicks', 'Target', 'var(--signal-target)']] as const).map(([field, label, colour]) => ({
    id: field, label, colour, unit: 'ticks', minimum: 0, maximum: 1000, interpolation: 'step',
    samples: samples.map(sample => ({timeMs: Number(BigInt(sample.atNs)) / 1e6, value: sample[field], rawSequence: sample.rawSequence, segment: report!.sessionRef})),
  }));
}

export function projectNodes(report: Snapshot | null) {
  const status = report?.latestStatus;
  return [
    {id: 'controller', name: 'Controller', role: 'Host', target: report?.requestedTargetTicks ?? null, position: null, atMs: null, raw: null},
    {id: 'motor', name: 'Motor ECU', role: 'Simulated', target: status?.targetTicks ?? null, position: status?.actualTicks ?? null,
      atMs: status ? Number(BigInt(status.atNs)) / 1e6 : null, raw: status?.rawSequence ?? null},
  ];
}
