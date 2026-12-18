import type { DiskSpaceSample } from '@/lib/models/overview/overview';

export interface DiskSpaceSummary {
  latestFreeBytes: number;
  /** Positive when free space grew over the period. */
  deltaBytes: number;
}

/** The chart needs two samples to describe a change; one point is not a history. */
export function diskSpaceSummary(samples: readonly DiskSpaceSample[]): DiskSpaceSummary | null {
  if (samples.length < 2) return null;
  const first = samples[0];
  const last = samples[samples.length - 1];
  return { latestFreeBytes: last.freeBytes, deltaBytes: last.freeBytes - first.freeBytes };
}

export function diskSpacePeriodStart(nowMs: number, days: number): number {
  return nowMs - days * 24 * 60 * 60 * 1000;
}
