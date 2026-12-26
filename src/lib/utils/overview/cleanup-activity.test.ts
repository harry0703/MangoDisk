import { describe, expect, it } from 'vitest';

import type { PresentedOperationRecord } from '@/lib/models/history/history';
import { cleanupActivity, localDayStart } from '@/lib/utils/overview/cleanup-activity';

// Local-time constructors keep the day boundaries independent of the test machine's zone.
const NOW = new Date(2026, 11, 18, 15, 30).getTime();
const day = (offset: number, hour = 12) => new Date(2026, 11, 18 + offset, hour).getTime();

function record(overrides: Partial<Extract<PresentedOperationRecord, { category: 'largeFileCleanup' }>> = {}) {
  return {
    schemaVersion: 1,
    operationId: 'operation',
    category: 'largeFileCleanup',
    startedAtMs: 0,
    finishedAtMs: day(0),
    outcome: 'completed',
    dryRun: false,
    selectedItemCount: 1,
    affectedItemCount: 1,
    expectedBytes: 0,
    releasedBytes: 1000,
    releasedBytesIsEstimate: false,
    failedItemCount: 0,
    details: { type: 'largeFileCleanup', payload: { items: [], omittedItemCount: 0 } },
    ...overrides,
  } as PresentedOperationRecord;
}

describe('cleanup activity', () => {
  it('creates one bucket per local day ending today', () => {
    const { days } = cleanupActivity([], NOW, 7);
    expect(days).toHaveLength(7);
    expect(days[6].dayStartMs).toBe(localDayStart(NOW));
    expect(days[0].dayStartMs).toBe(new Date(2026, 11, 12).getTime());
  });

  it('sums released bytes per day and counts operations', () => {
    const result = cleanupActivity(
      [record(), record({ releasedBytes: 500 }), record({ finishedAtMs: day(-2), releasedBytes: 200 })],
      NOW,
      7
    );
    expect(result.releasedBytes).toBe(1700);
    expect(result.cleanupCount).toBe(3);
    expect(result.days.map(bucket => bucket.bytes)).toEqual([0, 0, 0, 0, 200, 0, 1500]);
  });

  it('ignores dry runs, cancelled operations and non-cleanup categories', () => {
    const result = cleanupActivity(
      [
        record({ dryRun: true }),
        record({ outcome: 'cancelled' }),
        record({ category: 'startupManagement' } as never),
        record({ outcome: 'completedWithWarnings', releasedBytes: 100 }),
      ],
      NOW,
      7
    );
    expect(result.cleanupCount).toBe(1);
    expect(result.releasedBytes).toBe(100);
  });

  it('counts a cleanup without released bytes but keeps it out of the sum', () => {
    const result = cleanupActivity([record({ releasedBytes: null }), record({ releasedBytes: 0 })], NOW, 7);
    expect(result.cleanupCount).toBe(2);
    expect(result.releasedBytes).toBe(0);
  });

  it('filters records outside the selected period and in the future', () => {
    const records = [
      record({ finishedAtMs: day(-8) }),
      record({ finishedAtMs: day(-6) }),
      record({ finishedAtMs: day(1) }),
    ];
    expect(cleanupActivity(records, NOW, 7).cleanupCount).toBe(1);
    expect(cleanupActivity(records, NOW, 30).cleanupCount).toBe(2);
  });
});
