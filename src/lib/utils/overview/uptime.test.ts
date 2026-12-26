import { describe, expect, it } from 'vitest';

import { formatUptime, type UptimeUnit } from '@/lib/utils/overview/uptime';

const SUFFIX: Record<UptimeUnit, string> = { day: 'd', hour: 'h', minute: 'min' };
const format = (seconds: number) => formatUptime(seconds, (unit, count) => `${count} ${SUFFIX[unit]}`);

describe('uptime formatting', () => {
  it('shows days, hours and minutes', () => {
    expect(format(4 * 86_400 + 6 * 3600 + 13 * 60 + 59)).toBe('4 d 6 h 13 min');
  });

  it('keeps an empty hour when days are shown and drops leading zero units', () => {
    expect(format(2 * 86_400 + 5 * 60)).toBe('2 d 0 h 5 min');
    expect(format(4 * 3600 + 34 * 60)).toBe('4 h 34 min');
    expect(format(59 * 60)).toBe('59 min');
  });

  it('reports less than a minute and clamps invalid input to zero minutes', () => {
    expect(format(30)).toBe('0 min');
    expect(format(-5)).toBe('0 min');
  });
});
