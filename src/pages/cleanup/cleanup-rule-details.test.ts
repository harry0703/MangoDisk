import { describe, expect, it } from 'vitest';

import type { PresentedScanRuleResult } from '@/lib/models/cleanup/cleanup';

import { hasCleanupRuleDetails, isAggregateOnlyCleanupRule, worktreeRepositoryHeading } from './cleanup-rule-details';

function createRule(overrides: Partial<PresentedScanRuleResult> = {}): PresentedScanRuleResult {
  return {
    ruleId: 'fixture.rule',
    category: 'system',
    group: 'system',
    risk: 'safe',
    defaultSelected: true,
    recommendedSelected: true,
    bytes: 128,
    fileCount: 1,
    available: true,
    selectable: false,
    status: 'found',
    runningProcesses: [],
    requiresAppClose: false,
    sources: [],
    sourceCount: 0,
    sourcesTruncated: false,
    scanElapsedMs: 1,
    name: 'Fixture rule',
    categoryLabel: 'System',
    description: '',
    impact: '',
    ...overrides,
  };
}

describe('cleanup rule details', () => {
  it('exposes aggregate-only details without localized impact text', () => {
    const rule = createRule({ selectable: true });

    expect(isAggregateOnlyCleanupRule(rule)).toBe(true);
    expect(hasCleanupRuleDetails(rule)).toBe(true);
  });

  it('exposes application-close requirements without other details', () => {
    expect(hasCleanupRuleDetails(createRule({ requiresAppClose: true }))).toBe(true);
  });

  it('exposes source-backed and localized details independently', () => {
    const source = { path: '/fixture', bytes: 128, fileCount: 1, modifiedAtMs: null, blockReason: null } as const;

    expect(hasCleanupRuleDetails(createRule({ sources: [source], sourceCount: 1 }))).toBe(true);
    expect(hasCleanupRuleDetails(createRule({ description: 'Fixture description' }))).toBe(true);
    expect(hasCleanupRuleDetails(createRule({ impact: 'Fixture impact' }))).toBe(true);
  });

  it('keeps rules without inspectable facts collapsed', () => {
    expect(hasCleanupRuleDetails(createRule())).toBe(false);
  });
});

describe('worktree repository headings', () => {
  const source = (repository?: string) => ({
    path: `/work/${repository ?? 'plain'}-${Math.random()}`,
    bytes: 1,
    fileCount: 1,
    modifiedAtMs: null,
    blockReason: null,
    ...(repository ? { worktree: { repository, branch: null, state: 'merged' as const } } : {}),
  });

  it('marks only the first row of each repository group', () => {
    const sources = [source('/a'), source('/a'), source('/b'), source('/a')];

    expect(sources.map((_, index) => worktreeRepositoryHeading(sources, index))).toEqual(['/a', null, '/b', '/a']);
  });

  it('adds no heading to rows without worktree context', () => {
    const sources = [source(), source()];

    expect(worktreeRepositoryHeading(sources, 0)).toBeNull();
    expect(worktreeRepositoryHeading(sources, 5)).toBeNull();
  });
});
