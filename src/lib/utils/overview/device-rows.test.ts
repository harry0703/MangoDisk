import { describe, expect, it } from 'vitest';

import type { DeviceInformation } from '@/lib/models/overview/overview';
import { deviceRows, deviceRowsText, type DeviceRowText } from '@/lib/utils/overview/device-rows';

const text: DeviceRowText = {
  labels: {
    name: 'Name',
    model: 'Model',
    cpu: 'CPU',
    memory: 'Memory',
    gpu: 'GPU',
    system: 'System',
    uptime: 'Uptime',
  },
  cores: count => `${count} cores`,
  threads: count => `${count} threads`,
  memory: bytes => `${bytes / 1024 ** 3} GB`,
  uptime: seconds => `${seconds}s`,
};

const information: DeviceInformation = {
  schemaVersion: 1,
  computerName: 'Mac',
  model: 'MacBook Air · 15-inch · 2023',
  modelIdentifier: 'Mac14,15',
  cpuModel: 'Apple M2',
  cpuPhysicalCores: 8,
  cpuLogicalCores: 8,
  memoryTotalBytes: 16 * 1024 ** 3,
  operatingSystem: 'macOS',
  operatingSystemVersion: '15.7.7',
  architecture: 'arm64',
  uptimeSeconds: 90,
};

describe('device rows', () => {
  it('composes the rows from the native facts', () => {
    const values = Object.fromEntries(deviceRows(information, 'Apple M2', text).map(row => [row.id, row.value]));
    expect(values).toEqual({
      name: 'Mac',
      model: 'MacBook Air · 15-inch · 2023',
      cpu: 'Apple M2 · 8 cores · 8 threads',
      memory: '16 GB',
      gpu: 'Apple M2',
      system: 'macOS 15.7.7 · arm64',
      uptime: '90s',
    });
  });

  it('falls back to the model identifier and tolerates missing facts', () => {
    const rows = deviceRows(
      {
        ...information,
        model: null,
        cpuModel: null,
        cpuPhysicalCores: null,
        memoryTotalBytes: null,
        uptimeSeconds: null,
      },
      null,
      text
    );
    const values = Object.fromEntries(rows.map(row => [row.id, row.value]));
    expect(values.model).toBe('Mac14,15');
    expect(values.cpu).toBe('8 threads');
    expect(values).toMatchObject({ memory: null, gpu: null, uptime: null });
  });

  it('shows every row as unavailable before the native read finishes', () => {
    expect(deviceRows(null, null, text).every(row => row.value === null)).toBe(true);
  });

  it('copies only the available rows as plain text', () => {
    const rows = deviceRows(information, null, text);
    expect(deviceRowsText(rows)).toBe(
      [
        'Name: Mac',
        'Model: MacBook Air · 15-inch · 2023',
        'CPU: Apple M2 · 8 cores · 8 threads',
        'Memory: 16 GB',
        'System: macOS 15.7.7 · arm64',
        'Uptime: 90s',
      ].join('\n')
    );
  });
});
