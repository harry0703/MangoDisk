import type { OperationCategory, PresentedOperationRecord } from '@/lib/models/history/history';
import { displayedReleasedBytes } from '@/lib/utils/history/operation-record';

/** Operations that remove data; settings changes such as startup items release nothing. */
const CLEANUP_CATEGORIES: ReadonlySet<OperationCategory> = new Set([
  'deepCleanup',
  'largeFileCleanup',
  'duplicateFileCleanup',
  'applicationUninstall',
  'privacyCleanup',
]);

export interface CleanupDayBucket {
  /** Local midnight of the day. */
  dayStartMs: number;
  bytes: number;
}

export interface CleanupActivity {
  days: CleanupDayBucket[];
  releasedBytes: number;
  cleanupCount: number;
}

export function localDayStart(timestampMs: number): number {
  const date = new Date(timestampMs);
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/**
 * Buckets real cleanups of the last `days` local days, ending with the day of
 * `nowMs`. Dry runs and cancelled operations do not count; a counted operation
 * with no released bytes raises the count but not the chart.
 */
export function cleanupActivity(
  records: readonly PresentedOperationRecord[],
  nowMs: number,
  days: number
): CleanupActivity {
  const today = new Date(nowMs);
  const buckets: CleanupDayBucket[] = Array.from({ length: days }, (_, index) => ({
    dayStartMs: new Date(today.getFullYear(), today.getMonth(), today.getDate() - (days - 1 - index)).getTime(),
    bytes: 0,
  }));
  const byDay = new Map(buckets.map(bucket => [bucket.dayStartMs, bucket]));
  let releasedBytes = 0;
  let cleanupCount = 0;
  for (const record of records) {
    if (!CLEANUP_CATEGORIES.has(record.category) || record.dryRun || record.outcome === 'cancelled') continue;
    const bucket = byDay.get(localDayStart(record.finishedAtMs));
    if (!bucket) continue;
    cleanupCount += 1;
    const bytes = displayedReleasedBytes(record);
    if (Number.isFinite(bytes) && bytes > 0) {
      bucket.bytes += bytes;
      releasedBytes += bytes;
    }
  }
  return { days: buckets, releasedBytes, cleanupCount };
}
