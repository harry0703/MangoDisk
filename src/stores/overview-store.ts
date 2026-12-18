import { defineStore } from 'pinia';

import { LOG_DOMAINS, LOG_EVENTS } from '@/lib/models/diagnostics/telemetry';
import {
  DEFAULT_CLEANUP_PERIOD_DAYS,
  DEFAULT_DISK_SPACE_PERIOD_DAYS,
  type DeviceInformation,
  type DiskSpaceSample,
  type OverviewHistoryTab,
} from '@/lib/models/overview/overview';
import type { ResidentPanelPage, ResidentReading } from '@/lib/models/resident/resident';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { DeviceInformationService } from '@/lib/services/overview/device-information-service';
import { ResidentDisplayCatalogService } from '@/lib/services/resident/resident-display-catalog-service';
import { ResidentService } from '@/lib/services/resident/resident-service';
import { DiskSpaceHistoryService } from '@/lib/services/storage/disk-space-history-service';
import { diskSpacePeriodStart } from '@/lib/utils/overview/disk-space-summary';

interface OverviewState {
  reading: ResidentReading | null;
  readingFailed: boolean;
  deviceInformation: DeviceInformation | null;
  /** Wall-clock time of the native read; the displayed uptime advances from it. */
  deviceInformationReadAtMs: number | null;
  historyTab: OverviewHistoryTab;
  cleanupPeriodDays: number;
  diskSpacePeriodDays: number;
  diskSpaceSamples: DiskSpaceSample[];
  diskSpaceLoaded: boolean;
}

// The subscription is a lifecycle resource, not reactive state.
let liveReadings: ResidentDisplayCatalogService | null = null;

/**
 * Presents the live metrics that already feed the tray panel. The overview does
 * not sample anything itself: it subscribes to the resident coordinator's
 * readings for this window and reads cached native facts on demand.
 */
export const useOverviewStore = defineStore('overview', {
  state: (): OverviewState => ({
    reading: null,
    readingFailed: false,
    deviceInformation: null,
    deviceInformationReadAtMs: null,
    historyTab: 'cleanups',
    cleanupPeriodDays: DEFAULT_CLEANUP_PERIOD_DAYS,
    diskSpacePeriodDays: DEFAULT_DISK_SPACE_PERIOD_DAYS,
    diskSpaceSamples: [],
    diskSpaceLoaded: false,
  }),
  actions: {
    startReadings() {
      if (liveReadings) return;
      liveReadings = new ResidentDisplayCatalogService(
        reading => {
          this.reading = reading;
        },
        failed => {
          this.readingFailed = failed;
        }
      );
      void liveReadings.load();
    },
    stopReadings() {
      liveReadings?.dispose();
      liveReadings = null;
    },
    async loadDeviceInformation() {
      try {
        this.deviceInformation = await DeviceInformationService.read();
        this.deviceInformationReadAtMs = Date.now();
      } catch (error) {
        // The card keeps its rows and shows them as unavailable.
        LoggerService.warn(LOG_DOMAINS.overview, LOG_EVENTS.operationFailed, {
          operation: 'read_device_information',
          error,
        });
      }
    },
    async loadDiskSpaceSamples() {
      const days = this.diskSpacePeriodDays;
      try {
        const samples = await DiskSpaceHistoryService.list(diskSpacePeriodStart(Date.now(), days));
        // A newer period selection owns the chart; ignore the slower response.
        if (days === this.diskSpacePeriodDays) {
          this.diskSpaceSamples = samples;
          this.diskSpaceLoaded = true;
        }
      } catch (error) {
        LoggerService.warn(LOG_DOMAINS.overview, LOG_EVENTS.operationFailed, {
          operation: 'list_disk_space_samples',
          error,
        });
        if (days === this.diskSpacePeriodDays) this.diskSpaceLoaded = true;
      }
    },
    selectHistoryTab(tab: OverviewHistoryTab) {
      this.historyTab = tab;
      if (tab === 'diskSpace') void this.loadDiskSpaceSamples();
    },
    selectCleanupPeriod(days: number) {
      this.cleanupPeriodDays = days;
    },
    selectDiskSpacePeriod(days: number) {
      this.diskSpacePeriodDays = days;
      void this.loadDiskSpaceSamples();
    },
    async openPanel(page: ResidentPanelPage | null) {
      try {
        await ResidentService.openPanel(page ?? undefined);
      } catch (error) {
        LoggerService.warn(LOG_DOMAINS.overview, LOG_EVENTS.operationFailed, { operation: 'open_panel', error });
      }
    },
  },
});
