import type { PAGE_IDS } from '@/lib/models/shell/application-shell';
import type { ResidentPanelPage } from '@/lib/models/resident/resident';

/** Mirrors the Rust `DeviceInformation` IPC type; every fact except the OS may be unavailable. */
export interface DeviceInformation {
  schemaVersion: 1;
  computerName: string | null;
  model: string | null;
  modelIdentifier: string | null;
  cpuModel: string | null;
  cpuPhysicalCores: number | null;
  cpuLogicalCores: number | null;
  memoryTotalBytes: number | null;
  operatingSystem: string;
  operatingSystemVersion: string | null;
  architecture: string;
  uptimeSeconds: number | null;
}
export const DEVICE_INFORMATION_SCHEMA_VERSION = 1;

/** Mirrors the Rust `DiskSpaceSample` IPC type. */
export interface DiskSpaceSample {
  atMs: number;
  volume: string;
  totalBytes: number;
  freeBytes: number;
}

export const OVERVIEW_HISTORY_TABS = ['cleanups', 'diskSpace'] as const;
export type OverviewHistoryTab = (typeof OVERVIEW_HISTORY_TABS)[number];

export const CLEANUP_PERIOD_DAYS = [7, 30, 90] as const;
export const DISK_SPACE_PERIOD_DAYS = [1, 3, 7, 30, 90] as const;
export const DEFAULT_CLEANUP_PERIOD_DAYS = 30;
export const DEFAULT_DISK_SPACE_PERIOD_DAYS = 1;

export const OVERVIEW_METRIC_IDS = ['cpu', 'memory', 'gpu', 'cpuTemperature', 'network', 'disk'] as const;
export type OverviewMetricId = (typeof OVERVIEW_METRIC_IDS)[number];

/** A metric opens either a main-window page or one tab of the tray panel. */
export type OverviewMetricTarget =
  { kind: 'page'; page: typeof PAGE_IDS.memoryAnalysis } | { kind: 'panel'; page: ResidentPanelPage | null };

export type MetricLevel = 'normal' | 'high' | 'critical';
