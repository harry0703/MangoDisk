import { describe, expect, it } from 'vitest';

import { metricLevel } from '@/lib/utils/overview/metric-level';

describe('overview metric level', () => {
  it('uses the default usage thresholds', () => {
    expect(metricLevel('cpu', 27)).toBe('normal');
    expect(metricLevel('memory', 70)).toBe('high');
    expect(metricLevel('memory', 88)).toBe('high');
    expect(metricLevel('gpu', 90)).toBe('critical');
  });

  it('uses the default temperature thresholds', () => {
    expect(metricLevel('cpuTemperature', 59)).toBe('normal');
    expect(metricLevel('cpuTemperature', 60)).toBe('high');
    expect(metricLevel('cpuTemperature', 80)).toBe('critical');
  });

  it('treats a missing reading as normal', () => {
    expect(metricLevel('cpu', null)).toBe('normal');
  });
});
