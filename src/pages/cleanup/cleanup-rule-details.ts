import type { CleanupSourceDetail, PresentedScanRuleResult } from '@/lib/models/cleanup/cleanup';

export function isAggregateOnlyCleanupRule(rule: PresentedScanRuleResult): boolean {
  return rule.selectable && rule.sources.length === 0;
}

export function hasCleanupRuleDetails(rule: PresentedScanRuleResult): boolean {
  return (
    rule.sources.length > 0 ||
    isAggregateOnlyCleanupRule(rule) ||
    rule.requiresAppClose ||
    rule.runningProcesses.length > 0 ||
    Boolean(rule.description.trim() || rule.impact.trim())
  );
}

/**
 * Core orders linked-worktree sources by repository, so a repository heading belongs only above the
 * first row of each group. Returns null for rows that continue the previous group or have no repository.
 */
export function worktreeRepositoryHeading(sources: readonly CleanupSourceDetail[], index: number): string | null {
  const repository = sources[index]?.worktree?.repository;
  if (!repository) return null;
  return index === 0 || sources[index - 1]?.worktree?.repository !== repository ? repository : null;
}
