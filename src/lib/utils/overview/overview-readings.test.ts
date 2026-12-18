import { describe, expect, it } from 'vitest';

import type { ResourceReadings } from '@/lib/models/system-resources/system-resources';
import { gpuName, overviewReadings } from '@/lib/utils/overview/overview-readings';
import { emptyReadings } from '@/lib/utils/system-resources/system-resources';

function readings(): ResourceReadings {
  return {
    ...emptyReadings(),
    observedAtMs: 10_000,
    cpu: { status: 'ready', sampledAtMs: 9_000, value: { usedPercent: 27 } },
    memory: {
      status: 'ready',
      sampledAtMs: 9_000,
      value: {
        schemaVersion: 5,
        sampledAtMs: 9_000,
        processes: null,
        memory: { totalBytes: 1, usedBytes: 1, freeBytes: 0, swapUsedBytes: 0, pressure: 'normal', usedPercent: 88 },
      },
    },
    diskIo: {
      status: 'ready',
      sampledAtMs: 9_000,
      value: { readBytesPerSecond: 10, writtenBytesPerSecond: 20, totalReadBytes: '1', totalWrittenBytes: '2' },
    },
    gpuAdapters: [{ id: 'gpu0', name: 'Apple M3 Max' }],
  };
}

describe('overview readings', () => {
  it('maps available readings and leaves the rest unavailable', () => {
    expect(overviewReadings(readings())).toMatchObject({
      cpuPercent: 27,
      memoryPercent: 88,
      gpuPercent: null,
      cpuTemperatureCelsius: null,
      networkName: null,
      diskReadBytesPerSecond: 10,
      diskWriteBytesPerSecond: 20,
    });
  });

  it('is entirely unavailable before the first reading', () => {
    expect(Object.values(overviewReadings(null)).every(value => value === null)).toBe(true);
  });

  it('does not present a loading metric as zero', () => {
    expect(overviewReadings(emptyReadings()).cpuPercent).toBeNull();
  });

  it('falls back to the first catalogued GPU', () => {
    expect(gpuName(readings())).toBe('Apple M3 Max');
    expect(gpuName(emptyReadings())).toBeNull();
    expect(gpuName(null)).toBeNull();
  });
});
