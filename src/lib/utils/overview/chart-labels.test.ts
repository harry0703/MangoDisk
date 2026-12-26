import { describe, expect, it } from 'vitest';

import { chartDateLabel } from '@/lib/utils/overview/chart-labels';

const instant = new Date(2026, 11, 18, 15, 50).getTime();

describe('chart date labels', () => {
  it('formats a day without time by default', () => {
    expect(chartDateLabel(instant, 'en-US', false)).toBe('Dec 18');
  });

  it('adds a 24-hour time when requested', () => {
    expect(chartDateLabel(instant, 'en-US', true)).toMatch(/Dec 18.*15:50/u);
  });

  it('follows the requested locale', () => {
    expect(chartDateLabel(instant, 'ru-RU', false)).toMatch(/18\s+дек/u);
  });
});
