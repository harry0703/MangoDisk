import { describe, expect, it } from 'vitest';

import {
  DUPLICATE_ENTRY_DELETE_POLICIES,
  DUPLICATE_GROUP_KINDS,
  DUPLICATE_KEEPER_RULE_IDS,
} from '@/lib/models/storage/duplicate-file';
import type { DuplicateGroup } from '@/lib/models/storage/duplicate-file';

import * as DuplicateFileSelectionUtils from '@/lib/utils/storage/duplicate-file-selection';

const group: DuplicateGroup = {
  id: 'group-1',
  hash: 'hash-1',
  kind: DUPLICATE_GROUP_KINDS.file,
  bytesPerFile: 1024,
  fileCountPerEntry: 1,
  reclaimableBytes: 1024,
  entries: [
    {
      name: 'report.pdf',
      path: '/docs/report.pdf',
      parentPath: '/docs',
      bytes: 1024,
      allocatedBytes: 1024,
      modifiedAtMs: 1,
      deletePolicy: DUPLICATE_ENTRY_DELETE_POLICIES.cleanable,
    },
    {
      name: 'report-copy.pdf',
      path: '/archive/reports/report-copy.pdf',
      parentPath: '/archive/reports',
      bytes: 1024,
      allocatedBytes: 1024,
      modifiedAtMs: 2,
      deletePolicy: DUPLICATE_ENTRY_DELETE_POLICIES.cleanable,
    },
  ],
};

describe('duplicate file selection utilities', () => {
  it('selects removable copies while preserving selections from other groups', () => {
    expect(
      DuplicateFileSelectionUtils.toggleGroupCopies(
        ['/other/group-copy.pdf'],
        group,
        DUPLICATE_KEEPER_RULE_IDS.shortestPath
      )
    ).toEqual(['/other/group-copy.pdf', '/archive/reports/report-copy.pdf']);
  });

  it('clears only the active group when its suggested selection is already applied', () => {
    expect(
      DuplicateFileSelectionUtils.toggleGroupCopies(
        ['/other/group-copy.pdf', '/archive/reports/report-copy.pdf'],
        group,
        DUPLICATE_KEEPER_RULE_IDS.shortestPath
      )
    ).toEqual(['/other/group-copy.pdf']);
  });

  it('keeps every protected copy and selects all cleanable copies in the group', () => {
    const protectedGroup: DuplicateGroup = {
      ...group,
      entries: [
        { ...group.entries[0]!, deletePolicy: DUPLICATE_ENTRY_DELETE_POLICIES.protected },
        { ...group.entries[1]!, deletePolicy: DUPLICATE_ENTRY_DELETE_POLICIES.cleanable },
      ],
    };

    expect(
      DuplicateFileSelectionUtils.suggestedPaths([protectedGroup], DUPLICATE_KEEPER_RULE_IDS.shortestPath)
    ).toEqual(['/archive/reports/report-copy.pdf']);
    expect(
      DuplicateFileSelectionUtils.updateEntrySelection([], protectedGroup.entries[0]!, protectedGroup, true)
    ).toEqual([]);
  });

  it('never exposes protected entries as selected cleanup candidates', () => {
    const protectedGroup: DuplicateGroup = {
      ...group,
      entries: group.entries.map(entry => ({
        ...entry,
        deletePolicy: DUPLICATE_ENTRY_DELETE_POLICIES.protected,
      })),
    };

    expect(
      DuplicateFileSelectionUtils.selectedEntries(
        [protectedGroup],
        protectedGroup.entries.map(entry => entry.path)
      )
    ).toEqual([]);
  });

  describe('folder and inverted selection', () => {
    const rule = DUPLICATE_KEEPER_RULE_IDS.oldestModified;
    function groupOf(paths: string[], protectedPaths: string[] = []): DuplicateGroup {
      return {
        ...group,
        id: paths.join('|'),
        entries: paths.map((path, index) => ({
          ...group.entries[0]!,
          path,
          parentPath: path.slice(0, path.lastIndexOf('/')),
          modifiedAtMs: index,
          deletePolicy: protectedPaths.includes(path)
            ? DUPLICATE_ENTRY_DELETE_POLICIES.protected
            : DUPLICATE_ENTRY_DELETE_POLICIES.cleanable,
        })),
      };
    }

    it('adds copies from a folder and its subfolders without matching sibling prefixes', () => {
      const groups = [groupOf(['/a/1', '/b/1']), groupOf(['/a/2', '/b/sub/2']), groupOf(['/a/3', '/b-old/3'])];
      expect(DuplicateFileSelectionUtils.selectWithinFolder(['/a/3'], groups, '/b', rule)).toEqual([
        '/a/3',
        '/b/1',
        '/b/sub/2',
      ]);
    });

    it('keeps one copy by rule when the folder contains the whole group', () => {
      expect(
        DuplicateFileSelectionUtils.selectWithinFolder([], [groupOf(['/b/1', '/b/2', '/b/3'])], '/b', rule)
      ).toEqual(['/b/2', '/b/3']);
    });

    it('preserves earlier choices when the folder would complete a group selection', () => {
      const groups = [groupOf(['/a/1', '/b/1'])];
      expect(DuplicateFileSelectionUtils.selectWithinFolder(['/a/1'], groups, '/b', rule)).toEqual(['/a/1']);
    });

    it('never selects protected copies and may select every other copy beside them', () => {
      const groups = [groupOf(['/b/1', '/b/2', '/b/3'], ['/b/1'])];
      expect(DuplicateFileSelectionUtils.selectWithinFolder([], groups, '/b', rule)).toEqual(['/b/2', '/b/3']);
      expect(DuplicateFileSelectionUtils.invertSelection(['/b/2'], groups)).toEqual(['/b/3']);
    });

    it('inverts only groups with a selection and always leaves a copy', () => {
      const groups = [groupOf(['/a/1', '/b/1', '/c/1']), groupOf(['/a/2', '/b/2'])];
      const inverted = DuplicateFileSelectionUtils.invertSelection(['/a/1'], groups);
      expect(inverted).toEqual(['/b/1', '/c/1']);
      expect(DuplicateFileSelectionUtils.invertSelection(inverted, groups)).toEqual(['/a/1']);
    });
  });
});
