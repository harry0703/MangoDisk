<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import MdPageShell from '@/components/custom/md-page-shell.vue';
import type { CleanupScanResult } from '@/lib/models/cleanup/cleanup';
import type { PresentedOperationRecord } from '@/lib/models/history/history';
import type { OverviewMetricId } from '@/lib/models/overview/overview';
import { PAGE_IDS, type PageId } from '@/lib/models/shell/application-shell';
import type { VolumeInfo } from '@/lib/models/storage/volume';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { OperatingSystemService } from '@/lib/services/settings/operating-system-service';
import { useHistoryStore } from '@/stores/history-store';
import { useOverviewStore } from '@/stores/overview-store';
import { deviceRows, type DeviceRowText } from '@/lib/utils/overview/device-rows';
import { metricTarget } from '@/lib/utils/overview/metric-targets';
import { gpuName, overviewReadings } from '@/lib/utils/overview/overview-readings';
import { formatUptime } from '@/lib/utils/overview/uptime';

import MdCleanupRecommendationCard from './components/md-cleanup-recommendation-card.vue';
import MdDeviceInformationCard from './components/md-device-information-card.vue';
import MdDeviceStatusCard from './components/md-device-status-card.vue';
import MdDiskSpaceCard from './components/md-disk-space-card.vue';
import MdOverviewHistoryCard from './components/md-overview-history-card.vue';

defineProps<{
  disk: VolumeInfo | null;
  scan: CleanupScanResult | null;
  scanning: boolean;
  history: PresentedOperationRecord[];
}>();
const emit = defineEmits<{ navigate: [page: PageId]; scan: [] }>();
const { t } = useI18n({ useScope: 'global' });
const store = useOverviewStore();
const historyStore = useHistoryStore();
const platform = OperatingSystemService.currentPlatform();

// One minute keeps the uptime and the chart window current without a per-frame clock.
const CLOCK_INTERVAL_MS = 60_000;
const nowMs = ref(Date.now());
let clock: ReturnType<typeof setInterval> | undefined;

const readings = computed(() => overviewReadings(store.reading));
const uptimeSeconds = computed(() => {
  const information = store.deviceInformation;
  if (information?.uptimeSeconds == null || store.deviceInformationReadAtMs === null) return null;
  return information.uptimeSeconds + Math.max(0, (nowMs.value - store.deviceInformationReadAtMs) / 1000);
});
const rowText = computed<DeviceRowText>(() => ({
  labels: {
    name: t('overviewPage.deviceInformation.name'),
    model: t('overviewPage.deviceInformation.model'),
    cpu: t('systemStatus.cpuShort'),
    memory: t('overviewPage.memory'),
    gpu: t('systemStatus.gpu'),
    system: t('overviewPage.deviceInformation.system'),
    uptime: t('overviewPage.deviceInformation.uptime'),
  },
  cores: count => t('overviewPage.deviceInformation.cores', count),
  threads: count => t('overviewPage.deviceInformation.threads', count),
  memory: bytes => ByteSizeService.memory(bytes),
  uptime: seconds =>
    formatUptime(seconds, (unit, count) =>
      t(
        unit === 'day'
          ? 'overviewPage.deviceInformation.uptimeDays'
          : unit === 'hour'
            ? 'overviewPage.deviceInformation.uptimeHours'
            : 'overviewPage.deviceInformation.uptimeMinutes',
        { count }
      )
    ),
}));
const rows = computed(() =>
  deviceRows(
    store.deviceInformation && uptimeSeconds.value !== null
      ? { ...store.deviceInformation, uptimeSeconds: uptimeSeconds.value }
      : store.deviceInformation,
    gpuName(store.reading),
    rowText.value
  )
);

function openMetric(metric: OverviewMetricId) {
  const target = metricTarget(metric, platform);
  if (target.kind === 'page') emit('navigate', target.page);
  else void store.openPanel(target.page);
}

function refresh() {
  nowMs.value = Date.now();
  store.startReadings();
  void store.loadDeviceInformation();
  // Cleanups finish elsewhere; reload so the chart never shows stale records.
  void historyStore.load({ reportError: false });
  if (store.historyTab === 'diskSpace') void store.loadDiskSpaceSamples();
}

onMounted(() => {
  clock = setInterval(() => {
    nowMs.value = Date.now();
  }, CLOCK_INTERVAL_MS);
});
// The shell keeps pages alive; stop the live subscription while the page is hidden.
onActivated(refresh);
onDeactivated(() => store.stopReadings());
onBeforeUnmount(() => {
  clearInterval(clock);
  store.stopReadings();
});
</script>

<template>
  <MdPageShell :title="t('overviewPage.title')" content-width="wide">
    <div class="overview-grid">
      <MdDeviceStatusCard :readings="readings" @select="openMetric" @open-panel="store.openPanel(null)" />
      <MdDeviceInformationCard :rows="rows" />
      <MdCleanupRecommendationCard
        :scan="scan"
        :scanning="scanning"
        @open="emit('navigate', PAGE_IDS.cleanup)"
        @scan="emit('scan')"
      />
      <MdDiskSpaceCard :disk="disk" @analyze="emit('navigate', PAGE_IDS.analysis)" />
      <MdOverviewHistoryCard
        class="full-width"
        :history="history"
        :tab="store.historyTab"
        :cleanup-period-days="store.cleanupPeriodDays"
        :disk-space-period-days="store.diskSpacePeriodDays"
        :disk-samples="store.diskSpaceSamples"
        :disk-space-loaded="store.diskSpaceLoaded"
        :disk-name="disk?.name ?? null"
        :now-ms="nowMs"
        @select-tab="store.selectHistoryTab"
        @select-cleanup-period="store.selectCleanupPeriod"
        @select-disk-space-period="store.selectDiskSpacePeriod"
        @open-history="emit('navigate', PAGE_IDS.history)"
      />
    </div>
  </MdPageShell>
</template>

<style scoped>
.overview-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}
.full-width {
  grid-column: 1 / -1;
}
/* The page shell is the nearest container; stack the cards before they get cramped. */
@container (max-width: 720px) {
  .overview-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
