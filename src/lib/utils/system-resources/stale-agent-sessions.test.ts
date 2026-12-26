import { describe, expect, it } from 'vitest';

import { ageInDays } from './stale-agent-sessions';

describe('stale agent session presentation', () => {
  it('counts only whole days of age', () => {
    expect(ageInDays(3 * 86_400 - 1)).toBe(2);
    expect(ageInDays(3 * 86_400)).toBe(3);
    expect(ageInDays(20 * 86_400 + 5_000)).toBe(20);
  });
});
