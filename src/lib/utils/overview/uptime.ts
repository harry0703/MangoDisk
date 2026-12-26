export type UptimeUnit = 'day' | 'hour' | 'minute';

/**
 * Splits an uptime into the largest meaningful units, for example 4 d 6 h 13 min.
 * Leading zero units are omitted; minutes are always shown.
 */
export function formatUptime(seconds: number, formatPart: (unit: UptimeUnit, count: number) => string): string {
  const totalMinutes = Math.floor(Math.max(0, seconds) / 60);
  const days = Math.floor(totalMinutes / 1440);
  const hours = Math.floor((totalMinutes % 1440) / 60);
  const minutes = totalMinutes % 60;
  const parts: string[] = [];
  if (days > 0) parts.push(formatPart('day', days));
  if (days > 0 || hours > 0) parts.push(formatPart('hour', hours));
  parts.push(formatPart('minute', minutes));
  return parts.join(' ');
}
