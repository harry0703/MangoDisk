import { defineStore } from 'pinia';

import type { OpenFileHoldersResult } from '@/lib/models/filesystem/open-file-holders';
import { LOG_DOMAINS, LOG_EVENTS } from '@/lib/models/diagnostics/telemetry';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { OpenFileHolderService } from '@/lib/services/filesystem/open-file-holder-service';

import { useAppStore } from './app-store';

interface OpenFileHoldersState {
  path: string;
  result: OpenFileHoldersResult | null;
  searching: boolean;
}

export const useOpenFileHoldersStore = defineStore('openFileHolders', {
  state: (): OpenFileHoldersState => ({
    path: '',
    result: null,
    searching: false,
  }),
  actions: {
    async find(path?: string) {
      if (this.searching) return;
      const target = (path ?? this.path).trim();
      this.path = target;
      if (!target) return;
      this.searching = true;
      try {
        this.result = await OpenFileHolderService.find(target);
      } catch (error) {
        LoggerService.warn(LOG_DOMAINS.openFileHolders, LOG_EVENTS.openFileHoldersFailed, { path: target, error });
        useAppStore().reportError(error);
      } finally {
        this.searching = false;
      }
    },
  },
});
