import { invoke } from '@tauri-apps/api/core';

import type { OpenFileHoldersResult } from '@/lib/models/filesystem/open-file-holders';

export class OpenFileHolderService {
  static find(path: string): Promise<OpenFileHoldersResult> {
    return invoke<OpenFileHoldersResult>('find_open_file_holders', { path });
  }
}
