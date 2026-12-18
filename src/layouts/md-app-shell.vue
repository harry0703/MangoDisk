<script setup lang="ts">
import { FormatService } from '@/lib/services/presentation/format-service';
import type { AnalysisScanMode } from '@/lib/models/storage/analysis';
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { toast } from 'vue-sonner';

import { APP_UPDATE_STATUS_IDS } from '@/lib/models/updates/app-update';
import type {
  ApplicationLeftoverCandidate,
  ApplicationUninstallBatchSelection,
} from '@/lib/models/applications/application';
import type { ApplicationCloseMode } from '@/lib/models/applications/application-close';
import type { DirectoryEntryInfo } from '@/lib/models/storage/analysis';
import type { DuplicateFileEntry, DuplicateScanLocation } from '@/lib/models/storage/duplicate-file';
import type { LargeFileEntry, LargeFileScanMode } from '@/lib/models/storage/large-file';
import { CLEANUP_OPERATION_IDS, CLEANUP_SCAN_SCOPE_MODES, type CleanupScanScope } from '@/lib/models/cleanup/cleanup';
import {
  createSidebarLayoutState,
  isPageAvailableOnPlatform,
  PAGE_IDS,
  resizeSidebarLayout,
  toggleSidebarLayout,
} from '@/lib/models/shell/application-shell';
import type { AppSettings } from '@/lib/models/settings/settings';
import type { PageId } from '@/lib/models/shell/application-shell';
import { ApplicationWindowService } from '@/lib/services/shell/application-window-service';
import type { ResidentDestination } from '@/lib/models/resident/resident';
import { ResidentService } from '@/lib/services/resident/resident-service';
import { BackgroundUpdateService } from '@/lib/services/updates/background-update-service';
import { VolumeService } from '@/lib/services/storage/volume-service';
import { ApplicationMenuService } from '@/lib/services/shell/application-menu-service';
import { FileManagerService } from '@/lib/services/filesystem/file-manager-service';
import { LOG_DOMAINS, LOG_EVENTS } from '@/lib/models/diagnostics/telemetry';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { LinkService } from '@/lib/services/shell/link-service';
import { OperatingSystemService } from '@/lib/services/settings/operating-system-service';
import { ExplorerIntegrationService } from '@/lib/services/settings/explorer-integration-service';
import * as CleanupRuleTextUtils from '@/lib/utils/cleanup/cleanup-rule-text';
import { type CleanupRuleMessageResolver } from '@/lib/utils/cleanup/cleanup-rule-text';
import * as CleanupScanScopeUtils from '@/lib/utils/cleanup/cleanup-scan-scope';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { useAnalysisStore } from '@/stores/analysis-store';
import { useApplicationStore } from '@/stores/application-store';
import { useAppUpdateStore } from '@/stores/app-update-store';
import { useAppStore } from '@/stores/app-store';
import { useCleanupStore } from '@/stores/cleanup-store';
import { useDeveloperEnvironmentsStore } from '@/stores/developer-environments-store';
import { useDuplicateFilesStore } from '@/stores/duplicate-files-store';
import { useHistoryStore } from '@/stores/history-store';
import { useLargeFilesStore } from '@/stores/large-files-store';
import { useMemoryAnalysisStore } from '@/stores/memory-analysis-store';
import { useOpenFileHoldersStore } from '@/stores/open-file-holders-store';
import { usePrivacyStore } from '@/stores/privacy-store';
import { useStaleAgentSessionsStore } from '@/stores/stale-agent-sessions-store';
import { useStorageScopeStore } from '@/stores/storage-scope-store';
import { useStartupStore } from '@/stores/startup-store';
import { useSystemSettingsStore } from '@/stores/system-settings-store';
import { useSystemMaintenanceStore } from '@/stores/system-maintenance-store';

import CleanupPage from '@/pages/cleanup/index.vue';

import MdSidebar from './components/md-sidebar.vue';
import MdCleanupOperationOverlay from './components/md-cleanup-operation-overlay.vue';
import MdGlobalErrorFeedback from './components/md-global-error-feedback.vue';
import type { PermanentDeleteBatchResult } from '@/lib/models/filesystem/permanent-delete';
import MdPrivacyOperationOverlay from './components/md-privacy-operation-overlay.vue';
import MdStorageScanExclusionsEditor from './components/md-storage-scan-exclusions-editor.vue';
import MdWindowTitlebar from './components/md-window-titlebar.vue';
import { duplicateFileDeleteNotification } from './components/duplicate-file-delete-notification';

const MdFileDeleteResultDialog = defineAsyncComponent(() => import('./components/md-file-delete-result-dialog.vue'));

// Overview is the startup page and loads at once; cleanup stays eager because it is its main destination. Secondary pages remain separate chunks, while
// idle preloading and guarded navigation prevent their first render from
// replacing the current page with an empty async-component placeholder.
const loadAnalysisPage = () => import('@/pages/analysis/index.vue');
const loadApplicationUninstallPage = () => import('@/pages/application-uninstall/index.vue');
const loadDeveloperEnvironmentsPage = () => import('@/pages/developer-environments/index.vue');
const loadDuplicateFilesPage = () => import('@/pages/duplicate-files/index.vue');
const loadHistoryPage = () => import('@/pages/history/index.vue');
const loadLargeFilesPage = () => import('@/pages/large-files/index.vue');
const loadOverviewPage = () => import('@/pages/overview/index.vue');
const loadMemoryAnalysisPage = () => import('@/pages/memory-analysis/index.vue');
const loadOpenFileHoldersPage = () => import('@/pages/open-file-holders/index.vue');
const loadPrivacyPage = () => import('@/pages/privacy/index.vue');
const loadSettingsPage = () => import('@/pages/settings/index.vue');
const loadStaleAgentSessionsPage = () => import('@/pages/stale-agent-sessions/index.vue');
const loadStartupPage = () => import('@/pages/startup/index.vue');
const loadSystemOptimizationPage = () => import('@/pages/system-optimization/index.vue');
const loadSystemMaintenancePage = () => import('@/pages/system-maintenance/index.vue');
const pageLoaders: Partial<Record<PageId, () => Promise<unknown>>> = {
  [PAGE_IDS.analysis]: loadAnalysisPage,
  [PAGE_IDS.applicationUninstall]: loadApplicationUninstallPage,
  [PAGE_IDS.developerEnvironments]: loadDeveloperEnvironmentsPage,
  [PAGE_IDS.duplicateFiles]: loadDuplicateFilesPage,
  [PAGE_IDS.history]: loadHistoryPage,
  [PAGE_IDS.largeFiles]: loadLargeFilesPage,
  [PAGE_IDS.memoryAnalysis]: loadMemoryAnalysisPage,
  [PAGE_IDS.openFileHolders]: loadOpenFileHoldersPage,
  [PAGE_IDS.overview]: loadOverviewPage,
  [PAGE_IDS.privacy]: loadPrivacyPage,
  [PAGE_IDS.settings]: loadSettingsPage,
  [PAGE_IDS.staleAgentSessions]: loadStaleAgentSessionsPage,
  [PAGE_IDS.startup]: loadStartupPage,
  [PAGE_IDS.systemOptimization]: loadSystemOptimizationPage,
  [PAGE_IDS.systemMaintenance]: loadSystemMaintenancePage,
};
const AnalysisPage = defineAsyncComponent(loadAnalysisPage);
const ApplicationUninstallPage = defineAsyncComponent(loadApplicationUninstallPage);
const DeveloperEnvironmentsPage = defineAsyncComponent(loadDeveloperEnvironmentsPage);
const DuplicateFilesPage = defineAsyncComponent(loadDuplicateFilesPage);
const HistoryPage = defineAsyncComponent(loadHistoryPage);
const LargeFilesPage = defineAsyncComponent(loadLargeFilesPage);
const MemoryAnalysisPage = defineAsyncComponent(loadMemoryAnalysisPage);
const OpenFileHoldersPage = defineAsyncComponent(loadOpenFileHoldersPage);
const OverviewPage = defineAsyncComponent(loadOverviewPage);
// The startup page must not wait for the idle preload before its first render.
void loadOverviewPage();
const PrivacyPage = defineAsyncComponent(loadPrivacyPage);
const SettingsPage = defineAsyncComponent(loadSettingsPage);
const StaleAgentSessionsPage = defineAsyncComponent(loadStaleAgentSessionsPage);
const StartupPage = defineAsyncComponent(loadStartupPage);
const SystemOptimizationPage = defineAsyncComponent(loadSystemOptimizationPage);
const SystemMaintenancePage = defineAsyncComponent(loadSystemMaintenancePage);
const MdAboutDialog = defineAsyncComponent(() => import('./components/md-about-dialog.vue'));

const { rt, t, te, tm } = useI18n({ useScope: 'global' });

const CLEANUP_RULE_ENTRY_KEY = /^cleanupRules\.entries\.(.+)\.(name|description|impact)$/u;
type CleanupRuleEntry = Partial<Record<'description' | 'impact' | 'name', Parameters<typeof rt>[0]>>;

// Rule IDs contain dots, so resolve them as exact keys inside the entries
// object rather than allowing vue-i18n to interpret them as nested paths.
const resolveCleanupRuleMessage: CleanupRuleMessageResolver = (key, parameters) => {
  const entryMatch = CLEANUP_RULE_ENTRY_KEY.exec(key);
  if (entryMatch) {
    const entries = tm('cleanupRules.entries') as Record<string, CleanupRuleEntry>;
    const message = entries[entryMatch[1]]?.[entryMatch[2] as keyof CleanupRuleEntry];
    return message === undefined ? undefined : rt(message);
  }
  return te(key) ? t(key, parameters ?? {}) : undefined;
};

const store = useAppStore();
const appUpdateStore = useAppUpdateStore();
const cleanupStore = useCleanupStore();
const systemMaintenanceStore = useSystemMaintenanceStore();
const analysisStore = useAnalysisStore();
const applicationStore = useApplicationStore();
const fileDeleteResult = ref<PermanentDeleteBatchResult | null>(null);
const fileDeleteResultOpen = ref(false);
const cleanupOrchestrating = ref(false);
const deepCleanupCancelling = ref(false);
const cleanupCancellationRetried = ref(false);
const settingsFocusRevision = ref(0);
const displaySettingsRevision = ref(0);
watch(
  () => store.currentPage,
  page => {
    fileDeleteResultOpen.value = false;
    if (page !== PAGE_IDS.settings) displaySettingsRevision.value = 0;
  }
);
const scanExclusionsEditor = ref<InstanceType<typeof MdStorageScanExclusionsEditor> | null>(null);
function openScanExclusions() {
  void scanExclusionsEditor.value?.open();
}
const historyStore = useHistoryStore();
const largeFilesStore = useLargeFilesStore();
const privacyStore = usePrivacyStore();
const duplicateFilesStore = useDuplicateFilesStore();
const developerEnvironmentsStore = useDeveloperEnvironmentsStore();
const memoryAnalysisStore = useMemoryAnalysisStore();
const openFileHoldersStore = useOpenFileHoldersStore();
const staleAgentSessionsStore = useStaleAgentSessionsStore();
const storageScopeStore = useStorageScopeStore();
const startupStore = useStartupStore();
const systemSettingsStore = useSystemSettingsStore();
// WebKit can leave range-based media-query utilities in their collapsed state
// after a native window is narrowed and widened again. The explicit state also
// keeps a user's toggle separate from the responsive window-width decision.
const sidebarLayout = ref(createSidebarLayoutState(window.innerWidth, store.settings.sidebarExpanded));
const sidebarExpanded = computed(() => sidebarLayout.value.expanded);
const UPDATE_CHECK_ERROR_TOAST_ID = 'app-update-check-error';
const LARGE_FILE_DELETE_TOAST_ID = 'large-file-delete-result';
const DEEP_CLEANUP_TOAST_ID = 'deep-cleanup-result';
const customCleanupRuleNames = computed<Record<string, string>>(() =>
  cleanupStore.scanScope.mode === CLEANUP_SCAN_SCOPE_MODES.custom
    ? Object.fromEntries(cleanupStore.scanScope.rules.map(rule => [`custom.${rule.id}`, rule.name]))
    : {}
);
const localizedCleanupScan = computed(() =>
  cleanupStore.scan
    ? CleanupRuleTextUtils.snapshot(cleanupStore.scan, resolveCleanupRuleMessage, customCleanupRuleNames.value)
    : null
);
const localizedCleanupResult = computed(() =>
  cleanupStore.result
    ? CleanupRuleTextUtils.cleanupResult(cleanupStore.result, resolveCleanupRuleMessage, customCleanupRuleNames.value)
    : null
);
const localizedHistory = computed(() => CleanupRuleTextUtils.records(historyStore.records, resolveCleanupRuleMessage));
const cleanupBusy = computed(
  () =>
    cleanupOrchestrating.value ||
    cleanupStore.loading ||
    cleanupStore.closingApplications ||
    applicationStore.scanningLeftovers ||
    applicationStore.deletingLeftovers
);
// Custom title bars keep the application chrome visually continuous. macOS
// only needs a drag region beneath the native traffic lights, while Windows
// and Linux render explicit controls because native decorations are hidden.
const currentPlatform = OperatingSystemService.currentPlatform();
const isMacOs = currentPlatform === 'macos';
const isWindows = currentPlatform === 'windows';
const isLinux = currentPlatform === 'linux';
const customTitlebarPlatform = computed<'linux' | 'macos' | 'windows' | null>(() => {
  if (isMacOs) return 'macos';
  if (isWindows) return 'windows';
  if (isLinux) return 'linux';
  return null;
});
const cleanupLoadingMessage = computed(() => {
  if (cleanupStore.operation === CLEANUP_OPERATION_IDS.cancelling) return t('loading.cancelling');
  if (cleanupStore.operation === CLEANUP_OPERATION_IDS.previewing) return t('loading.previewing');
  if (cleanupStore.operation === CLEANUP_OPERATION_IDS.cleaning) return t('loading.cleaning');
  return t('loading.scanning');
});
const destructiveCleanupActive = computed(
  () =>
    (cleanupStore.loading && cleanupStore.operation === CLEANUP_OPERATION_IDS.cleaning) ||
    applicationStore.deletingLeftovers
);
watch(
  () => cleanupStore.executionProgress,
  progress => {
    if (!progress || !deepCleanupCancelling.value || cleanupCancellationRetried.value) return;
    // The execution listener is registered before Core starts. A very fast click
    // can therefore send cancellation while no guard exists yet. The first
    // progress event proves that the guard is active and safely retries the
    // idempotent request before cleanup leaves validation.
    cleanupCancellationRetried.value = true;
    void cleanupStore.cancelExecution().catch(() => undefined);
  }
);

async function openExternalLink(url: string) {
  try {
    await LinkService.open(url);
  } catch (error) {
    store.reportError(error);
  }
}
const busyPages = computed<PageId[]>(() => [
  ...(cleanupBusy.value ? [PAGE_IDS.cleanup] : []),
  ...(analysisStore.pending || analysisStore.deleting ? [PAGE_IDS.analysis] : []),
  ...(largeFilesStore.loading || largeFilesStore.deleting ? [PAGE_IDS.largeFiles] : []),
  ...(duplicateFilesStore.loading || duplicateFilesStore.deleting ? [PAGE_IDS.duplicateFiles] : []),
  ...(applicationStore.scanningUninstallCatalog ||
  applicationStore.preparingUninstall ||
  applicationStore.executingUninstall
    ? [PAGE_IDS.applicationUninstall]
    : []),
  ...(privacyStore.scanning || privacyStore.preparing || privacyStore.executing ? [PAGE_IDS.privacy] : []),
  ...(startupStore.scanning || startupStore.preparingChange || startupStore.executingChange ? [PAGE_IDS.startup] : []),
  ...(systemSettingsStore.scanning || systemSettingsStore.preparing || systemSettingsStore.executing
    ? [PAGE_IDS.systemOptimization]
    : []),
  ...(systemMaintenanceStore.scanning || systemMaintenanceStore.executing ? [PAGE_IDS.systemMaintenance] : []),
  ...(developerEnvironmentsStore.busy ? [PAGE_IDS.developerEnvironments] : []),
  ...(memoryAnalysisStore.analyzing ? [PAGE_IDS.memoryAnalysis] : []),
  ...(openFileHoldersStore.busy ? [PAGE_IDS.openFileHolders] : []),
  ...(staleAgentSessionsStore.busy ? [PAGE_IDS.staleAgentSessions] : []),
  ...(historyStore.loading ? [PAGE_IDS.history] : []),
]);

let stopAnalysisLaunch: (() => void) | undefined;
const pendingAnalysisDirectory = ref<string | null>(null);
let openingAnalysisDirectory = false;

async function openPendingAnalysisDirectory() {
  if (openingAnalysisDirectory || busyPages.value.length || !pendingAnalysisDirectory.value) return;
  openingAnalysisDirectory = true;
  const path = pendingAnalysisDirectory.value;
  pendingAnalysisDirectory.value = null;
  try {
    if (await navigate(PAGE_IDS.analysis)) await analyze(path, true, true);
  } finally {
    openingAnalysisDirectory = false;
    if (shellMounted) void openPendingAnalysisDirectory();
  }
}

watch(
  () => busyPages.value.length,
  () => {
    void openPendingAnalysisDirectory();
  }
);
const administratorRestartBusy = ref(false);
const administratorRestartDisabled = computed(
  () => busyPages.value.length > 0 || appUpdateStore.busy || cleanupStore.privilegedScanRuleId !== null
);
async function restartAsAdministrator(analysisScanId?: number) {
  if (administratorRestartBusy.value || administratorRestartDisabled.value || !isWindows) return;
  administratorRestartBusy.value = true;
  try {
    const launched = await ApplicationWindowService.restartAsAdministrator(analysisScanId);
    if (!launched) administratorRestartBusy.value = false;
  } catch (error) {
    administratorRestartBusy.value = false;
    LoggerService.warn('application-window', 'administrator_restart_failed', { error });
    toast.error(t('cleanup.privilegedScan.restartFailed'));
  }
}
const noticePages = computed<PageId[]>(() => (appUpdateStore.updateNoticeUnread ? [PAGE_IDS.settings] : []));

let navigationRequest = 0;
let diskInitialization: Promise<void> | null = null;
let historyInitialization: Promise<void> | null = null;
let unlistenResident: (() => void) | null = null;
let unlistenOpenAbout: (() => void) | null = null;
let shellMounted = true;
let stopUpdateNotice: (() => void) | undefined;
let stopDiskWatch: (() => void) | undefined;

function initializeDisks(): Promise<void> {
  diskInitialization ??= store.initialize().then(() => storageScopeStore.initialize());
  return diskInitialization;
}

function initializePageData(page: PageId): Promise<void> {
  if (page === PAGE_IDS.history) {
    historyInitialization ??= historyStore.load();
    return historyInitialization;
  }
  if (page === PAGE_IDS.analysis || page === PAGE_IDS.largeFiles || page === PAGE_IDS.duplicateFiles) {
    return initializeDisks();
  }
  return Promise.resolve();
}

function preloadFeaturePages() {
  const preload = () => {
    void Promise.allSettled(
      Object.entries(pageLoaders)
        .filter(([page]) => isPageAvailableOnPlatform(page as PageId, currentPlatform))
        .map(([, loadPage]) => loadPage())
    );
    // Disk inventory is useful to two feature pages but is not required to
    // render the startup cleanup page. Begin it only after the first frame is
    // interactive, while guarded navigation still waits if users arrive first.
    void initializeDisks()
      .then(() => {
        if (!shellMounted) return undefined;
        return VolumeService.watchCapacity(() => store.refreshDisks());
      })
      .then(stop => {
        if (shellMounted) stopDiskWatch = stop;
        else stop?.();
      })
      .catch(error => store.reportError(error));
  };
  const requestIdleCallback = (window as Window & { requestIdleCallback?: Window['requestIdleCallback'] })
    .requestIdleCallback;
  if (requestIdleCallback) {
    requestIdleCallback.call(window, preload, { timeout: 1200 });
  } else {
    globalThis.setTimeout(preload, 200);
  }
}

function syncSidebarExpansion() {
  sidebarLayout.value = resizeSidebarLayout(sidebarLayout.value, window.innerWidth);
}

function toggleSidebar() {
  sidebarLayout.value = toggleSidebarLayout(sidebarLayout.value);
  store.setSidebarExpanded(sidebarLayout.value.expanded);
}

onMounted(() => {
  window.addEventListener('resize', syncSidebarExpansion);
  syncSidebarExpansion();
  cleanupStore.initialize();
  preloadFeaturePages();
  void appUpdateStore.initialize();
  // Every window reads the same native result. Acquiring a download handle
  // from a completed check does not issue another network request.
  void BackgroundUpdateService.watch(notice => {
    if (notice.checked) {
      void appUpdateStore.check(false);
    }
  })
    .then(stop => {
      if (shellMounted) stopUpdateNotice = stop;
      else stop();
    })
    .catch(error => store.reportError(error));
  void connectWindowNavigation();
  if (isWindows) {
    void ExplorerIntegrationService.watchAnalysisLaunch(path => {
      pendingAnalysisDirectory.value = path;
      if (busyPages.value.length || openingAnalysisDirectory) {
        toast.info(t('settings.explorerIntegration.queued'));
      }
      void openPendingAnalysisDirectory();
    })
      .then(stop => {
        if (shellMounted) stopAnalysisLaunch = stop;
        else stop();
      })
      .catch(error => store.reportError(error));
  }
  void ApplicationMenuService.onOpenAbout(() => {
    void openAboutSettings();
  })
    .then(unlisten => {
      if (shellMounted) {
        unlistenOpenAbout = unlisten;
      } else {
        unlisten();
      }
    })
    .catch(error => store.reportError(error));
});

async function handleResidentDestination(destination: ResidentDestination) {
  if (destination === 'main') return;
  if (destination === 'about') {
    await openAboutSettings();
    return;
  }
  if (destination === 'displaySettings') {
    if (await navigate(PAGE_IDS.settings)) displaySettingsRevision.value += 1;
    return;
  }
  await navigate(
    destination === 'applications'
      ? PAGE_IDS.applicationUninstall
      : destination === 'settings'
        ? PAGE_IDS.settings
        : PAGE_IDS.cleanup
  );
}

async function connectWindowNavigation() {
  try {
    const unlisten = await ResidentService.onNavigate(destination => {
      void handleResidentDestination(destination);
    });
    if (shellMounted) unlistenResident = unlisten;
    else {
      unlisten();
      return;
    }
  } catch (error) {
    store.reportError(error);
  }
  if (!shellMounted) return;
  // Subscription precedes readiness so the first Settings/About request survives lazy creation.
  const destination = await ApplicationWindowService.showAfterMount();
  if (shellMounted && destination) await handleResidentDestination(destination);
}

onBeforeUnmount(() => {
  shellMounted = false;
  window.removeEventListener('resize', syncSidebarExpansion);
  stopUpdateNotice?.();
  stopDiskWatch?.();
  unlistenOpenAbout?.();
  unlistenResident?.();
  stopAnalysisLaunch?.();
});

async function navigate(page: PageId) {
  const destination = isPageAvailableOnPlatform(page, currentPlatform) ? page : PAGE_IDS.cleanup;
  const request = ++navigationRequest;
  try {
    await Promise.all([pageLoaders[destination]?.(), initializePageData(destination)]);
    if (request === navigationRequest) {
      store.navigate(destination);
      if (destination === PAGE_IDS.settings && appUpdateStore.updateNoticeUnread) {
        settingsFocusRevision.value += 1;
      }
      return true;
    }
  } catch (error) {
    store.reportError(error);
  }
  return false;
}

async function openAboutSettings() {
  await navigate(PAGE_IDS.settings);
  settingsFocusRevision.value += 1;
  appUpdateStore.showAbout();
  if (!appUpdateStore.update && !appUpdateStore.busy) {
    await appUpdateStore.check(true, false);
  }
}

async function checkForUpdates() {
  await appUpdateStore.check(true);
  if (appUpdateStore.status !== APP_UPDATE_STATUS_IDS.error) return;
  toast.error(t('settings.updateCheckFailedTitle'), {
    description: appUpdateStore.checkError || t('settings.updateCheckUnknownError'),
    id: UPDATE_CHECK_ERROR_TOAST_ID,
  });
}

function saveSettings(settings: AppSettings) {
  store.saveSettings(settings);
}

function scanStartupCatalog() {
  if (startupStore.scanning) return;
  return startupStore.scan();
}

async function executeStartupChange() {
  await startupStore.executeChange(t('startup.change.authorizationPromptMacos'));
  if (startupStore.lastChangeResult) await historyStore.load({ reportError: false });
}

async function clearHistoryData() {
  await historyStore.clear();
}

function analyze(path?: string, refresh = false, setHome = false, scanMode?: AnalysisScanMode) {
  // A rapid second navigation can arrive before Vue propagates the Store's
  // pending state back into the page props. Ignore that same-domain request
  // instead of submitting duplicate work to Core.
  if (analysisStore.pending || analysisStore.deleting) return;
  return analysisStore.analyze(path, refresh, setHome, scanMode);
}

async function deleteAnalysisEntriesPermanently(entries: DirectoryEntryInfo[]) {
  const result = await analysisStore.deleteManyPermanently(entries);
  if (result && !result.failed.length && !result.notAttemptedPaths.length) {
    toast.success(t('analysis.deleteCompleted'), {
      description: t('analysis.deleteResultSummary', {
        removed: FormatService.integer(result.removedPaths.length),
        failed: FormatService.integer(result.failed.length),
        skipped: FormatService.integer(result.notAttemptedPaths.length),
      }),
    });
  }
}

function deleteAnalysisEntryPermanently(entry: DirectoryEntryInfo) {
  return analysisStore.deletePermanently(entry);
}

function findLargeFiles(paths: string[], scanMode: LargeFileScanMode) {
  return largeFilesStore.find(paths, store.settings.largeFileMinimumBytes, scanMode);
}

function updateLargeFileMinimum(minimumBytes: number) {
  if (minimumBytes === store.settings.largeFileMinimumBytes) return;
  saveSettings({ ...store.settings, largeFileMinimumBytes: minimumBytes });
  void largeFilesStore.filter(minimumBytes);
}

async function deleteLargeFilesPermanently(entries: LargeFileEntry[]) {
  const result = await largeFilesStore.deleteManyPermanently(entries);
  if (!result) return;
  const description = t(
    'largeFiles.deleteCompletedDescription',
    {
      count: FormatService.integer(result.removedPaths.length),
      size: ByteSizeService.bytes(result.releasedBytes),
      failed: FormatService.integer(result.failed.length),
    },
    result.removedPaths.length
  );
  const absentCount = result.alreadyAbsentPaths?.length ?? 0;
  const absentDescription = absentCount
    ? ` · ${t('fileDeletion.reasons.notFound')}: ${FormatService.integer(absentCount)}`
    : '';
  const options = { description: description + absentDescription, id: LARGE_FILE_DELETE_TOAST_ID };
  if (result.failed.length) toast.warning(t('largeFiles.deleteCompletedWithWarnings'), options);
  else toast.success(t('largeFiles.deleteCompleted'), options);
}

function findDuplicateFiles(locations: DuplicateScanLocation[]) {
  return duplicateFilesStore.find(locations, store.settings.duplicateFileMinimumBytes);
}

function updateDuplicateFileMinimum(minimumBytes: number) {
  if (minimumBytes === store.settings.duplicateFileMinimumBytes) return;
  saveSettings({ ...store.settings, duplicateFileMinimumBytes: minimumBytes });
}

function updateDuplicateKeeperRule(keeperRule: AppSettings['duplicateKeeperRule']) {
  if (keeperRule === store.settings.duplicateKeeperRule) return;
  saveSettings({ ...store.settings, duplicateKeeperRule: keeperRule });
}

async function deleteDuplicateFilesPermanently(entries: DuplicateFileEntry[]) {
  const result = await duplicateFilesStore.deletePermanently(entries);
  if (!result) return;
  if (result.failed.length) {
    fileDeleteResult.value = result;
    fileDeleteResultOpen.value = false;
  }
  const notification = duplicateFileDeleteNotification(
    result,
    t,
    { integer: value => FormatService.integer(value), bytes: value => ByteSizeService.bytes(value) },
    () => {
      fileDeleteResult.value = result;
      fileDeleteResultOpen.value = true;
    }
  );
  toast[notification.tone](notification.title, notification.options);
}

function scanApplications() {
  return applicationStore.scanUninstallCatalog();
}

function prepareApplicationUninstall(selections: ApplicationUninstallBatchSelection[]) {
  return applicationStore.prepareUninstall(selections);
}

function closeApplicationsBeforeCleanup(ruleIds: string[], mode: ApplicationCloseMode) {
  return cleanupStore.closeApplications(ruleIds, mode);
}

function closeApplicationsBeforeUninstall(applicationIds: string[], mode: ApplicationCloseMode) {
  return applicationStore.closeUninstallApplications(applicationIds, mode);
}

function executeApplicationUninstall() {
  return applicationStore.executePreparedUninstall(t('applicationUninstall.authorizationPromptMacos'));
}

async function openPath(path: string) {
  await executeFileManagerAction(() => FileManagerService.reveal(path));
}

async function executeFileManagerAction(action: () => Promise<void>) {
  try {
    await action();
  } catch (error) {
    store.reportError(error);
  }
}

async function openAnalysisEntry(scanId: number, path: string) {
  await executeFileManagerAction(() => FileManagerService.openAnalysisEntry(scanId, path));
}

async function openLargeFileEntry(scanId: number, path: string) {
  await executeFileManagerAction(() => FileManagerService.openLargeFileEntry(scanId, path));
}

async function openDuplicateFileEntry(scanId: number, path: string) {
  await executeFileManagerAction(() => FileManagerService.openDuplicateFileEntry(scanId, path));
}

async function scanCleanup(scanScope: CleanupScanScope) {
  cleanupOrchestrating.value = true;
  try {
    const completed = await cleanupStore.scanCandidates(scanScope);
    if (!completed) return;
    if (CleanupScanScopeUtils.includesStandardCleanup(scanScope) && !cleanupStore.scanExcludedNames.length) {
      await applicationStore.scanLeftovers();
    } else {
      applicationStore.clearLeftoverResults();
      if (cleanupStore.scanExcludedNames.length && CleanupScanScopeUtils.includesStandardCleanup(scanScope)) {
        LoggerService.info(LOG_DOMAINS.cleanup, LOG_EVENTS.operationDeferred, {
          operation: 'scan_application_leftovers',
          reason: 'nameExclusionsUnsupported',
          excludedNameCount: cleanupStore.scanExcludedNames.length,
          outcome: 'skipped',
        });
      }
    }
  } finally {
    cleanupOrchestrating.value = false;
  }
}

async function executeCleanup(leftovers: ApplicationLeftoverCandidate[]) {
  cleanupOrchestrating.value = true;
  deepCleanupCancelling.value = false;
  cleanupCancellationRetried.value = false;
  const deepCleanupOperationId = crypto.randomUUID();
  const executesCleanupRules = cleanupStore.selectedRuleIds.length > 0;
  try {
    if (!(await cleanupStore.validateNameExclusionsForExecution(leftovers.length > 0))) return;
    if (executesCleanupRules) {
      const completed = await cleanupStore.execute(false, deepCleanupOperationId);
      // Do not clear the cleanup error by starting a second operation after a
      // fatal failure. Ordinary partial results may continue, while an explicit
      // user cancellation stops the complete deep-cleanup workflow.
      if (!completed || deepCleanupCancelling.value) return;
    }
    if (leftovers.length && !deepCleanupCancelling.value) {
      if (!(await cleanupStore.validateNameExclusionsForExecution(true))) return;
      await applicationStore.deleteLeftoversPermanently(leftovers, deepCleanupOperationId);
      if (!applicationStore.lastResult || deepCleanupCancelling.value) return;
    }
    const cleanupResult = executesCleanupRules ? cleanupStore.result : null;
    const leftoverResult = leftovers.length ? applicationStore.lastResult : null;
    const releasedBytes = (cleanupResult?.releasedBytes ?? 0) + (leftoverResult?.releasedBytes ?? 0);
    const affectedItemCount = (cleanupResult?.affectedItemCount ?? 0) + (leftoverResult?.affectedItemCount ?? 0);
    const failedItemCount = (cleanupResult?.failedItemCount ?? 0) + (leftoverResult?.failedItemCount ?? 0);
    const description = t(
      'cleanup.completedDescription',
      {
        count: FormatService.integer(affectedItemCount),
        size: ByteSizeService.bytes(releasedBytes),
        failed: FormatService.integer(failedItemCount),
      },
      affectedItemCount
    );
    const options = { description, id: DEEP_CLEANUP_TOAST_ID };
    if (failedItemCount) toast.warning(t('cleanup.completedWithWarnings'), options);
    else toast.success(t('cleanup.completed'), options);
  } finally {
    cleanupOrchestrating.value = false;
    deepCleanupCancelling.value = false;
    cleanupCancellationRetried.value = false;
  }
}

async function cancelDeepCleanup() {
  if (deepCleanupCancelling.value || !destructiveCleanupActive.value) return;
  // Set the workflow flag before invoking Core. This closes the short boundary
  // between cache cleanup and leftover cleanup, where neither native operation
  // may be active yet but the second phase must still not start.
  deepCleanupCancelling.value = true;
  const requests: Promise<void>[] = [];
  if (cleanupStore.loading && cleanupStore.operation === CLEANUP_OPERATION_IDS.cleaning) {
    requests.push(cleanupStore.cancelExecution());
  }
  if (applicationStore.deletingLeftovers) {
    requests.push(applicationStore.cancelLeftoverDeletion());
  }
  await Promise.allSettled(requests);
}
</script>

<template>
  <main
    class="app-shell"
    :class="{
      'custom-titlebar': customTitlebarPlatform,
      'macos-overlay': isMacOs,
      'desktop-custom-titlebar': isWindows || isLinux,
      'sidebar-expanded': sidebarExpanded,
    }"
  >
    <MdWindowTitlebar
      v-if="customTitlebarPlatform"
      :platform="customTitlebarPlatform"
      :sidebar-expanded="sidebarExpanded"
    />
    <MdSidebar
      :current-page="store.currentPage"
      :busy-pages="busyPages"
      :notice-pages="noticePages"
      :platform="currentPlatform"
      :expanded="sidebarExpanded"
      @navigate="navigate"
      @toggle="toggleSidebar"
    />
    <div class="content-shell">
      <KeepAlive>
        <OverviewPage
          v-if="store.currentPage === PAGE_IDS.overview"
          :disk="store.disk"
          :scan="cleanupStore.scan"
          :scanning="cleanupBusy"
          :history="localizedHistory"
          @navigate="navigate"
          @scan="scanCleanup(cleanupStore.scanScope)"
        />
        <SystemOptimizationPage v-else-if="store.currentPage === PAGE_IDS.systemOptimization" />
        <SystemMaintenancePage v-else-if="store.currentPage === PAGE_IDS.systemMaintenance" />
        <CleanupPage
          v-else-if="store.currentPage === PAGE_IDS.cleanup"
          :disk="store.disk"
          :disks="store.disks"
          :scan="localizedCleanupScan"
          :scan-scope="cleanupStore.scanScope"
          :selected-rule-ids="cleanupStore.selectedRuleIds"
          :source-selections="cleanupStore.sourceSelections"
          :selected-bytes="cleanupStore.selectedBytes"
          :result="localizedCleanupResult"
          :leftovers="applicationStore.leftovers"
          :leftover-result="applicationStore.lastResult"
          :scanning-leftovers="applicationStore.scanningLeftovers"
          :deleting-leftovers="applicationStore.deletingLeftovers"
          :progress="cleanupStore.scanProgress"
          :loading-message="cleanupLoadingMessage"
          :operation="cleanupStore.operation"
          :busy="cleanupBusy"
          :closing-applications="cleanupStore.closingApplications"
          :close-result="cleanupStore.applicationCloseResult"
          :privileged-scan-rule-id="cleanupStore.privilegedScanRuleId"
          :administrator-restart-busy="administratorRestartBusy"
          :administrator-restart-disabled="administratorRestartDisabled"
          @scan="scanCleanup"
          @toggle-source="cleanupStore.toggleSource"
          @select-all="cleanupStore.setRulesSelected"
          @execute="executeCleanup"
          @cancel="cleanupStore.cancelScan()"
          @close-applications="closeApplicationsBeforeCleanup"
          @open="openPath"
          @privileged-scan="cleanupStore.scanPreviousInstallationsWithPrivileges()"
          @restart-as-administrator="restartAsAdministrator"
          @open-exclusions="openScanExclusions"
        />
        <AnalysisPage
          v-else-if="store.currentPage === PAGE_IDS.analysis"
          :result="analysisStore.result"
          :cached-results="analysisStore.cache"
          :excluded-folders="analysisStore.scanExcludedFolders"
          :excluded-names="analysisStore.scanExcludedNames"
          :home-path="analysisStore.homePath"
          :disk="store.disk"
          :disks="store.disks"
          :progress="analysisStore.progress"
          :busy="analysisStore.pending"
          :cancelling="analysisStore.cancelling"
          :deleting="analysisStore.deleting"
          :deleting-path="analysisStore.deletingPath"
          :recovering="analysisStore.recovering"
          :recovery-required="analysisStore.recoveryRequired"
          :delete-batch-result="analysisStore.lastDeleteBatchResult"
          :administrator-restart-busy="administratorRestartBusy"
          :administrator-restart-disabled="administratorRestartDisabled"
          @restart-as-administrator="restartAsAdministrator"
          @analyze="analyze"
          @cancel="analysisStore.cancel()"
          @error="store.reportError"
          @open-exclusions="openScanExclusions"
          @open-entry="openAnalysisEntry"
          @reveal="openPath"
          @delete="deleteAnalysisEntryPermanently"
          @delete-many="deleteAnalysisEntriesPermanently"
        />
        <LargeFilesPage
          v-else-if="store.currentPage === PAGE_IDS.largeFiles"
          :disk="store.disk"
          :disks="store.disks"
          :result="largeFilesStore.result"
          :progress="largeFilesStore.progress"
          :minimum-bytes="store.settings.largeFileMinimumBytes"
          :busy="largeFilesStore.loading"
          :cancelling="largeFilesStore.cancelling"
          :deleting="largeFilesStore.deleting"
          @find="findLargeFiles"
          @update-minimum="updateLargeFileMinimum"
          @cancel="largeFilesStore.cancel()"
          @error="store.reportError"
          @open-entry="openLargeFileEntry"
          @reveal="openPath"
          @delete-many="deleteLargeFilesPermanently"
          @open-exclusions="openScanExclusions"
        />
        <DuplicateFilesPage
          v-else-if="store.currentPage === PAGE_IDS.duplicateFiles"
          :disk="store.disk"
          :disks="store.disks"
          :result="duplicateFilesStore.result"
          :result-complete="duplicateFilesStore.resultComplete"
          :has-more="duplicateFilesStore.hasMore"
          :loading-more="duplicateFilesStore.loadingMore"
          :progress="duplicateFilesStore.progress"
          :busy="duplicateFilesStore.loading"
          :cancelling="duplicateFilesStore.cancelling"
          :deleting="duplicateFilesStore.deleting"
          :minimum-bytes="store.settings.duplicateFileMinimumBytes"
          :keeper-rule="store.settings.duplicateKeeperRule"
          @find="findDuplicateFiles"
          @update-minimum="updateDuplicateFileMinimum"
          @update-keeper-rule="updateDuplicateKeeperRule"
          @cancel="duplicateFilesStore.cancel()"
          @error="store.reportError"
          @open-entry="openDuplicateFileEntry"
          @reveal="openPath"
          @delete="deleteDuplicateFilesPermanently"
          @load-more="duplicateFilesStore.loadMore"
          @open-exclusions="openScanExclusions"
        />
        <ApplicationUninstallPage
          v-else-if="store.currentPage === PAGE_IDS.applicationUninstall"
          :catalog="applicationStore.uninstallCatalog"
          :scanning="applicationStore.scanningUninstallCatalog"
          :cancelling="applicationStore.cancellingUninstallCatalog"
          :progress="applicationStore.uninstallProgress"
          :execution-progress="applicationStore.uninstallExecutionProgress"
          :plan="applicationStore.uninstallPlan"
          :preview="applicationStore.uninstallPreview"
          :last-result="applicationStore.uninstallLastResult"
          :preparing="applicationStore.preparingUninstall"
          :executing="applicationStore.executingUninstall"
          :cancelling-execution="applicationStore.cancellingUninstall"
          :cancellation-revision="applicationStore.uninstallCancellationRevision"
          :closing-applications="applicationStore.closingUninstallApplications"
          :close-result="applicationStore.uninstallCloseResult"
          @scan="scanApplications"
          @record-removed="applicationStore.removeUninstallCatalogRecord"
          @cancel-scan="applicationStore.cancelUninstallCatalogScan()"
          @prepare="prepareApplicationUninstall"
          @cancel-plan="applicationStore.clearPreparedUninstall()"
          @execute="executeApplicationUninstall"
          @cancel-execution="applicationStore.cancelUninstallExecution()"
          @close-applications="closeApplicationsBeforeUninstall"
          @open="openPath"
        />
        <PrivacyPage v-else-if="store.currentPage === PAGE_IDS.privacy" />
        <StartupPage
          v-else-if="store.currentPage === PAGE_IDS.startup"
          :catalog="startupStore.catalog"
          :scanning="startupStore.scanning"
          :cancelling="startupStore.cancelling"
          :preparing-change="startupStore.preparingChange"
          :executing-change="startupStore.executingChange"
          :cancelling-change="startupStore.cancellingChange"
          :pending-plan="startupStore.pendingPlan"
          :last-change-result="startupStore.lastChangeResult"
          @scan="scanStartupCatalog"
          @cancel="startupStore.cancelScan()"
          @prepare-change="startupStore.prepareChange($event.itemIds, $event.desiredState)"
          @cancel-change="startupStore.clearPendingPlan()"
          @cancel-change-execution="startupStore.cancelChange()"
          @execute-change="executeStartupChange"
          @open="openPath"
          @error="store.reportError"
        />
        <DeveloperEnvironmentsPage v-else-if="store.currentPage === PAGE_IDS.developerEnvironments" />
        <OpenFileHoldersPage v-else-if="store.currentPage === PAGE_IDS.openFileHolders" />
        <MemoryAnalysisPage v-else-if="store.currentPage === PAGE_IDS.memoryAnalysis" />
        <StaleAgentSessionsPage v-else-if="store.currentPage === PAGE_IDS.staleAgentSessions" />
        <HistoryPage
          v-else-if="store.currentPage === PAGE_IDS.history"
          :history="localizedHistory"
          :busy="historyStore.loading"
          @clear="clearHistoryData"
        />
        <SettingsPage
          v-else-if="store.currentPage === PAGE_IDS.settings"
          :settings="store.settings"
          :focus-revision="settingsFocusRevision"
          :display-settings-revision="displaySettingsRevision"
          @save="saveSettings"
          @error="store.reportError"
          @open-scan-exclusions="openScanExclusions"
        />
      </KeepAlive>
    </div>

    <MdGlobalErrorFeedback />
    <MdFileDeleteResultDialog v-if="fileDeleteResult" v-model:open="fileDeleteResultOpen" :result="fileDeleteResult" />
    <MdStorageScanExclusionsEditor ref="scanExclusionsEditor" @error="store.reportError" />
    <MdCleanupOperationOverlay
      :rules="localizedCleanupScan?.rules ?? []"
      :cancelling="deepCleanupCancelling"
      @cancel="cancelDeepCleanup"
    />
    <MdPrivacyOperationOverlay @cancel="privacyStore.cancelExecution()" />

    <MdAboutDialog
      v-if="appUpdateStore.dialogOpen"
      :open="appUpdateStore.dialogOpen"
      :status="appUpdateStore.status"
      :action="appUpdateStore.update?.action ?? null"
      :current-version="appUpdateStore.currentVersion"
      :version="appUpdateStore.update?.version ?? ''"
      :notes="appUpdateStore.update?.notes ?? ''"
      :check-error="appUpdateStore.checkError"
      :downloaded-bytes="appUpdateStore.downloadedBytes"
      :total-bytes="appUpdateStore.totalBytes"
      :action-error="appUpdateStore.actionError"
      :failure-stage="appUpdateStore.failureStage"
      @close="appUpdateStore.dismiss()"
      @check="checkForUpdates"
      @download="appUpdateStore.download()"
      @manual-download="appUpdateStore.openManualDownload()"
      @install="appUpdateStore.installDownloaded()"
      @restart="appUpdateStore.restartApplication()"
      @open-link="openExternalLink"
    />
  </main>
</template>

<style scoped>
@reference "@assets/main.css";
.app-shell {
  --titlebar-height: 0px;
  --window-controls-width: 144px;
  --sidebar-width: var(--layout-sidebar-collapsed-width);
  --sidebar-transition-duration: 240ms;
  --sidebar-transition-easing: cubic-bezier(0.22, 1, 0.36, 1);
  display: flex;
  width: 100%;
  height: 100vh;
  overflow: hidden;
  @apply bg-sidebar text-foreground;
}
.app-shell.sidebar-expanded {
  --sidebar-width: var(--layout-sidebar-expanded-width);
}
.macos-overlay {
  --titlebar-height: 34px;
}
.desktop-custom-titlebar {
  --titlebar-height: var(--layout-page-header-height);
}
.custom-titlebar :deep(.sidebar) {
  padding-top: var(--titlebar-height);
}
.content-shell {
  flex: 1;
  min-width: 0;
  height: 100vh;
  overflow: hidden;
  border-radius: 12px 0 0;
  @apply bg-background;
}
</style>
