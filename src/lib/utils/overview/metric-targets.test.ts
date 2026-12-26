import { describe, expect, it } from 'vitest';

import { OVERVIEW_METRIC_IDS } from '@/lib/models/overview/overview';
import { PAGE_IDS } from '@/lib/models/shell/application-shell';
import { metricTarget } from '@/lib/utils/overview/metric-targets';

describe('overview metric targets', () => {
  it('opens the memory page for RAM and the matching tray tab for every other metric', () => {
    expect(metricTarget('memory', 'macos')).toEqual({ kind: 'page', page: PAGE_IDS.memoryAnalysis });
    expect(metricTarget('cpu', 'macos')).toEqual({ kind: 'panel', page: 'cpu' });
    expect(metricTarget('cpuTemperature', 'windows')).toEqual({ kind: 'panel', page: 'cpu' });
    expect(metricTarget('gpu', 'macos')).toEqual({ kind: 'panel', page: 'gpu' });
    expect(metricTarget('network', 'windows')).toEqual({ kind: 'panel', page: 'network' });
    expect(metricTarget('disk', 'macos')).toEqual({ kind: 'panel', page: 'disk' });
  });

  it('falls back to the default tab where the platform panel lacks the tab', () => {
    expect(metricTarget('cpu', 'linux')).toEqual({ kind: 'panel', page: 'cpu' });
    for (const metric of ['gpu', 'network', 'disk'] as const) {
      expect(metricTarget(metric, 'linux')).toEqual({ kind: 'panel', page: null });
    }
  });

  it('maps every overview metric to a target', () => {
    for (const metric of OVERVIEW_METRIC_IDS) expect(metricTarget(metric, 'macos')).toBeDefined();
  });
});
