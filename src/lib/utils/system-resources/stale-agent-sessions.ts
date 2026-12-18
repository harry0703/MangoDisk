const SECONDS_PER_DAY = 24 * 60 * 60;

export function ageInDays(ageSeconds: number): number {
  return Math.floor(ageSeconds / SECONDS_PER_DAY);
}
