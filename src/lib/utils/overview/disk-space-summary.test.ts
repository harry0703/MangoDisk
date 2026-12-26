import { describe, expect, it } from 'vitest';

import type { DiskSpaceSample } from '@/lib/models/overview/overview';
import { diskSpacePeriodStart, diskSpaceSummary } from '@/lib/utils/overview/disk-space-summary';

const sample = (atMs: number, freeBytes: number): DiskSpaceSample => ({
  atMs,
  volume: '/',
  totalBytes: 1000,
  freeBytes,
});

describe('disk space summary', () => {
  it('reports the latest value and the change across the period', () => {
    expect(diskSpaceSummary([sample(1, 600), sample(2, 580), sample(3, 590)])).toEqual({
      latestFreeBytes: 590,
      deltaBytes: -10,
    });
    expect(diskSpaceSummary([sample(1, 500), sample(2, 520)])?.deltaBytes).toBe(20);
  });

  it('needs at least two samples', () => {
    expect(diskSpaceSummary([])).toBeNull();
    expect(diskSpaceSummary([sample(1, 600)])).toBeNull();
  });

  it('starts the period a whole number of days before now', () => {
    expect(diskSpacePeriodStart(10 * 86_400_000, 3)).toBe(7 * 86_400_000);
  });
});
