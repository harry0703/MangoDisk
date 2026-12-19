import { invoke } from '@tauri-apps/api/core';

import type { DiskSpaceSample } from '@/lib/models/overview/overview';

export class DiskSpaceHistoryService {
  static list(sinceMs: number): Promise<DiskSpaceSample[]> {
    return invoke<DiskSpaceSample[]>('list_disk_space_samples', { sinceMs });
  }
}
