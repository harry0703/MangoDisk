import { describe, expect, it } from 'vitest';

import { axisTicks, barGeometry, lineGeometry, nearestIndex } from '@/lib/utils/overview/chart-geometry';

describe('overview chart geometry', () => {
  it('places ticks at zero, the middle and the maximum', () => {
    expect(axisTicks(8)).toEqual([0, 4, 8]);
  });

  it('scales bars against the maximum and keeps them inside their slots', () => {
    const bars = barGeometry([0, 5, 10], 10);
    expect(bars.map(bar => bar.height)).toEqual([0, 50, 100]);
    bars.forEach((bar, index) => {
      expect(bar.x).toBeGreaterThanOrEqual((100 / 3) * index);
      expect(bar.x + bar.width).toBeLessThanOrEqual((100 / 3) * (index + 1));
    });
  });

  it('draws nothing for an empty scale', () => {
    expect(barGeometry([0, 0], 0).every(bar => bar.height === 0)).toBe(true);
  });

  it('maps samples onto the time axis with free space growing upwards', () => {
    const geometry = lineGeometry(
      [
        { atMs: 0, value: 0 },
        { atMs: 50, value: 5 },
        { atMs: 100, value: 10 },
      ],
      0,
      100,
      10
    );
    expect(geometry.points).toEqual([
      { x: 0, y: 100 },
      { x: 50, y: 50 },
      { x: 100, y: 0 },
    ]);
    expect(geometry.line).toBe('M0 100 L50 50 L100 0');
    expect(geometry.area).toBe('M0 100 L50 50 L100 0 L100 100 L0 100 Z');
  });

  it('clamps points outside the window and handles no points', () => {
    expect(lineGeometry([{ atMs: -10, value: 20 }], 0, 100, 10).points).toEqual([{ x: 0, y: 0 }]);
    expect(lineGeometry([], 0, 100, 10)).toEqual({ line: '', area: '', points: [] });
  });

  it('finds the nearest entry to the pointer', () => {
    expect(nearestIndex([10, 50, 90], 60)).toBe(1);
    expect(nearestIndex([], 10)).toBe(-1);
  });
});
