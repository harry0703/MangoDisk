import { defaultColorRule, type ColorRule } from '@/lib/models/resident/resident-color-rules';
import type { MetricLevel } from '@/lib/models/overview/overview';

export type LevelMetricId = 'cpu' | 'memory' | 'gpu' | 'cpuTemperature';

function matches(rule: ColorRule, value: number): boolean {
  switch (rule.condition) {
    case 'below':
      return value < rule.value;
    case 'range':
      return value >= rule.from && value < rule.to;
    case 'atLeast':
      return value >= rule.value;
  }
}

/**
 * Classifies a reading with the same default thresholds as the resident status
 * display, so the overview and the tray panel agree on what counts as high.
 */
export function metricLevel(metric: LevelMetricId, value: number | null): MetricLevel {
  if (value === null) return 'normal';
  const color = defaultColorRule(metric).rules.find(rule => matches(rule, value))?.color;
  if (color === 'red') return 'critical';
  return color === 'orange' || color === 'yellow' ? 'high' : 'normal';
}
