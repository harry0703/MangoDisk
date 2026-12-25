import { DUPLICATE_ENTRY_DELETE_POLICIES, DUPLICATE_KEEPER_RULE_IDS } from '@/lib/models/storage/duplicate-file';
import type { DuplicateFileEntry, DuplicateGroup, DuplicateKeeperRuleId } from '@/lib/models/storage/duplicate-file';
import * as PathUtils from '@/lib/utils/filesystem/path';
/**
 * Selects every cleanable copy when protection already supplies a keeper;
 * otherwise preserves one suggested keeper per group.
 * Changing the policy can recompute selections without filesystem I/O.
 */
export function keeper(
  entries: readonly DuplicateFileEntry[],
  rule: DuplicateKeeperRuleId
): DuplicateFileEntry | undefined {
  return [...entries].sort((left, right) => compare(left, right, rule))[0];
}
export function suggestedPaths(groups: readonly DuplicateGroup[], rule: DuplicateKeeperRuleId): string[] {
  return groups.flatMap(group => suggestedGroupPaths(group, rule));
}
export function suggestedGroupPaths(group: DuplicateGroup, rule: DuplicateKeeperRuleId): string[] {
  const protectedEntries = group.entries.filter(
    entry => entry.deletePolicy === DUPLICATE_ENTRY_DELETE_POLICIES.protected
  );
  if (protectedEntries.length) {
    return group.entries
      .filter(entry => entry.deletePolicy === DUPLICATE_ENTRY_DELETE_POLICIES.cleanable)
      .map(entry => entry.path);
  }
  const suggestedKeeper = keeper(group.entries, rule);
  return group.entries.filter(entry => entry.path !== suggestedKeeper?.path).map(entry => entry.path);
}
export function selectedEntries(
  groups: readonly DuplicateGroup[],
  selectedPaths: readonly string[]
): DuplicateFileEntry[] {
  const selected = new Set(selectedPaths);
  // Treat Core's delete policy as authoritative even if stale UI state or a
  // future caller supplies a protected path in the selection list.
  return groups
    .flatMap(group => group.entries)
    .filter(entry => selected.has(entry.path) && entry.deletePolicy === DUPLICATE_ENTRY_DELETE_POLICIES.cleanable);
}
export function updateEntrySelection(
  selectedPaths: readonly string[],
  entry: DuplicateFileEntry,
  group: DuplicateGroup,
  selected: boolean
): string[] {
  const next = new Set(selectedPaths);
  if (entry.deletePolicy === DUPLICATE_ENTRY_DELETE_POLICIES.protected) return [...selectedPaths];
  if (selected) {
    // Every interaction must leave at least one copy in the group.
    const hasOtherKeeper = group.entries.some(item => item.path !== entry.path && !next.has(item.path));
    if (!hasOtherKeeper) return [...selectedPaths];
    next.add(entry.path);
  } else {
    next.delete(entry.path);
  }
  return [...next];
}
export function selectGroupCopies(
  selectedPaths: readonly string[],
  group: DuplicateGroup,
  rule: DuplicateKeeperRuleId
): string[] {
  const suggested = new Set(suggestedGroupPaths(group, rule));
  const next = new Set(selectedPaths);
  group.entries.forEach(entry => {
    if (suggested.has(entry.path)) next.add(entry.path);
    else next.delete(entry.path);
  });
  return [...next];
}
export function toggleGroupCopies(
  selectedPaths: readonly string[],
  group: DuplicateGroup,
  rule: DuplicateKeeperRuleId
): string[] {
  const suggested = new Set(suggestedGroupPaths(group, rule));
  const selected = new Set(selectedPaths);
  const selectionApplied = group.entries.every(entry => selected.has(entry.path) === suggested.has(entry.path));
  if (!selectionApplied) return selectGroupCopies(selectedPaths, group, rule);
  // Clearing only this group preserves selections made in every other
  // duplicate group and makes the group action behave as a true toggle.
  group.entries.forEach(entry => selected.delete(entry.path));
  return [...selected];
}
/**
 * Adds every cleanable copy inside a folder, including its subfolders. When
 * that would select a whole group, the rule picks one of the newly added
 * copies to keep, so earlier manual choices stay intact.
 */
export function selectWithinFolder(
  selectedPaths: readonly string[],
  groups: readonly DuplicateGroup[],
  folder: string,
  rule: DuplicateKeeperRuleId
): string[] {
  const folderKey = PathUtils.comparisonKey(folder);
  const next = new Set(selectedPaths);
  for (const group of groups) {
    const added = group.entries.filter(
      entry =>
        entry.deletePolicy === DUPLICATE_ENTRY_DELETE_POLICIES.cleanable &&
        !next.has(entry.path) &&
        PathUtils.isSameOrChildKey(PathUtils.comparisonKey(entry.path), folderKey)
    );
    if (!added.length) continue;
    added.forEach(entry => next.add(entry.path));
    if (group.entries.every(entry => next.has(entry.path))) next.delete(keeper(added, rule)!.path);
  }
  return [...next];
}
/**
 * Swaps selected and unselected copies in groups that already have a
 * selection. The previously selected copies become the keepers; inverting an
 * untouched group would select every copy, so those groups stay unchanged.
 */
export function invertSelection(selectedPaths: readonly string[], groups: readonly DuplicateGroup[]): string[] {
  const selected = new Set(selectedPaths);
  const next = new Set(selectedPaths);
  for (const group of groups) {
    const cleanable = group.entries.filter(entry => entry.deletePolicy === DUPLICATE_ENTRY_DELETE_POLICIES.cleanable);
    if (!cleanable.some(entry => selected.has(entry.path))) continue;
    for (const entry of cleanable) {
      if (selected.has(entry.path)) next.delete(entry.path);
      else next.add(entry.path);
    }
  }
  return [...next];
}
function compare(left: DuplicateFileEntry, right: DuplicateFileEntry, rule: DuplicateKeeperRuleId): number {
  if (rule === DUPLICATE_KEEPER_RULE_IDS.shortestName) {
    return (
      left.name.length - right.name.length ||
      left.name.localeCompare(right.name, undefined, { numeric: true }) ||
      compareShortestPath(left, right)
    );
  }
  if (rule === DUPLICATE_KEEPER_RULE_IDS.oldestModified) {
    return compareModifiedTime(left, right, false) || compareShortestPath(left, right);
  }
  if (rule === DUPLICATE_KEEPER_RULE_IDS.newestModified) {
    return compareModifiedTime(left, right, true) || compareShortestPath(left, right);
  }
  /*
   * Preserve the shortest path by default, then use modification time and
   * the full path as deterministic tie-breakers.
   */
  return (
    left.path.length - right.path.length ||
    compareModifiedTime(left, right, false) ||
    left.path.localeCompare(right.path, undefined, { numeric: true })
  );
}
function compareShortestPath(left: DuplicateFileEntry, right: DuplicateFileEntry): number {
  return left.path.length - right.path.length || left.path.localeCompare(right.path, undefined, { numeric: true });
}
/**
 * Files without modification times sort after known values. Stable path
 * ordering resolves groups where every timestamp is unavailable.
 */
function compareModifiedTime(left: DuplicateFileEntry, right: DuplicateFileEntry, newestFirst: boolean): number {
  if (left.modifiedAtMs === null && right.modifiedAtMs === null) return 0;
  if (left.modifiedAtMs === null) return 1;
  if (right.modifiedAtMs === null) return -1;
  return newestFirst ? right.modifiedAtMs - left.modifiedAtMs : left.modifiedAtMs - right.modifiedAtMs;
}
