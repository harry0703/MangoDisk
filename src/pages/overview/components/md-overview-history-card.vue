<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdIcon from '@/components/icons/md-icon.vue';
import type { PresentedOperationRecord } from '@/lib/models/history/history';
import {
  CLEANUP_PERIOD_DAYS,
  DISK_SPACE_PERIOD_DAYS,
  OVERVIEW_HISTORY_TABS,
  type DiskSpaceSample,
  type OverviewHistoryTab,
} from '@/lib/models/overview/overview';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import { FormatService } from '@/lib/services/presentation/format-service';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { chartDateLabel } from '@/lib/utils/overview/chart-labels';
import { cleanupActivity } from '@/lib/utils/overview/cleanup-activity';
import { diskSpacePeriodStart, diskSpaceSummary } from '@/lib/utils/overview/disk-space-summary';

import MdOverviewCard from './md-overview-card.vue';
import MdOverviewChart, { type OverviewChartPoint } from './md-overview-chart.vue';

const props = defineProps<{
  history: PresentedOperationRecord[];
  tab: OverviewHistoryTab;
  cleanupPeriodDays: number;
  diskSpacePeriodDays: number;
  diskSamples: DiskSpaceSample[];
  diskSpaceLoaded: boolean;
  diskName: string | null;
  nowMs: number;
}>();
const emit = defineEmits<{
  selectTab: [tab: OverviewHistoryTab];
  selectCleanupPeriod: [days: number];
  selectDiskSpacePeriod: [days: number];
  openHistory: [];
}>();
const { locale, t } = useI18n({ useScope: 'global' });

const TAB_LABEL_KEYS = {
  cleanups: 'overviewPage.history.cleanups',
  diskSpace: 'overviewPage.history.diskSpace',
} as const;
const periods = computed(() => (props.tab === 'cleanups' ? CLEANUP_PERIOD_DAYS : DISK_SPACE_PERIOD_DAYS));
const selectedPeriod = computed(() => (props.tab === 'cleanups' ? props.cleanupPeriodDays : props.diskSpacePeriodDays));
function periodLabel(days: number): string {
  return t('overviewPage.history.days', days);
}
function selectPeriod(days: number) {
  if (props.tab === 'cleanups') emit('selectCleanupPeriod', days);
  else emit('selectDiskSpacePeriod', days);
}

const activity = computed(() => cleanupActivity(props.history, props.nowMs, props.cleanupPeriodDays));
const cleanupPoints = computed<OverviewChartPoint[]>(() =>
  activity.value.days.map(day => ({
    atMs: day.dayStartMs,
    value: day.bytes,
    label: chartDateLabel(day.dayStartMs, locale.value, false),
  }))
);

// Short periods need the time of day to tell samples apart.
const diskLabelsWithTime = computed(() => props.diskSpacePeriodDays <= 3);
const diskStartMs = computed(() => diskSpacePeriodStart(props.nowMs, props.diskSpacePeriodDays));
const diskPoints = computed<OverviewChartPoint[]>(() =>
  props.diskSamples.map(sample => ({
    atMs: sample.atMs,
    value: sample.freeBytes,
    label: chartDateLabel(sample.atMs, locale.value, true),
  }))
);
const diskSummary = computed(() => diskSpaceSummary(props.diskSamples));
const diskDelta = computed(() => {
  const delta = diskSummary.value?.deltaBytes ?? 0;
  const size = ByteSizeService.diskCapacity(Math.abs(delta));
  if (delta === 0) return t('overviewPage.history.unchanged');
  return t(delta < 0 ? 'overviewPage.history.lessOverPeriod' : 'overviewPage.history.moreOverPeriod', { size });
});

function formatBytes(value: number): string {
  return value <= 0 ? '0' : ByteSizeService.diskCapacity(value);
}
function cleanupTick(timestampMs: number): string {
  return chartDateLabel(timestampMs, locale.value, false);
}
function diskTick(timestampMs: number): string {
  return chartDateLabel(timestampMs, locale.value, diskLabelsWithTime.value);
}
</script>

<template>
  <MdOverviewCard :title="t('overviewPage.history.title')" hide-header>
    <div class="toolbar">
      <div class="tabs" role="tablist" :aria-label="t('overviewPage.history.title')">
        <button
          v-for="id in OVERVIEW_HISTORY_TABS"
          :id="`overview-history-tab-${id}`"
          :key="id"
          type="button"
          role="tab"
          class="tab"
          :class="{ active: tab === id }"
          :aria-selected="tab === id"
          aria-controls="overview-history-panel"
          @click="emit('selectTab', id)"
        >
          {{ t(TAB_LABEL_KEYS[id]) }}
        </button>
      </div>
      <div class="controls">
        <div class="periods" role="group" :aria-label="t('overviewPage.history.period')">
          <button
            v-for="days in periods"
            :key="days"
            type="button"
            class="period"
            :class="{ active: selectedPeriod === days }"
            :aria-pressed="selectedPeriod === days"
            @click="selectPeriod(days)"
          >
            {{ periodLabel(days) }}
          </button>
        </div>
        <button v-if="tab === 'cleanups'" type="button" class="history-link" @click="emit('openHistory')">
          {{ t('overviewPage.history.openHistory')
          }}<MdIcon :name="ICON_NAMES.chevronRight" :size="14" aria-hidden="true" />
        </button>
        <span v-else-if="diskName" class="volume">
          <MdIcon :name="ICON_NAMES.hardDrive" :size="15" aria-hidden="true" /><span>{{ diskName }}</span>
        </span>
      </div>
    </div>

    <div id="overview-history-panel" role="tabpanel" :aria-labelledby="`overview-history-tab-${tab}`" class="panel">
      <template v-if="tab === 'cleanups'">
        <div class="summary">
          <span>{{ t('overviewPage.history.removed') }}</span>
          <strong class="summary-value">{{ ByteSizeService.diskCapacity(activity.releasedBytes) }}</strong>
          <span>{{
            t('overviewPage.history.cleanupCount', { count: FormatService.integer(activity.cleanupCount) })
          }}</span>
        </div>
        <MdOverviewChart
          v-if="activity.cleanupCount > 0"
          kind="bars"
          :points="cleanupPoints"
          :start-ms="activity.days[0]?.dayStartMs ?? nowMs"
          :end-ms="activity.days[activity.days.length - 1]?.dayStartMs ?? nowMs"
          :format-value="formatBytes"
          :format-tick="cleanupTick"
          :label="t('overviewPage.history.cleanupChart')"
        />
        <div v-else class="empty">
          <strong>{{
            t('overviewPage.history.emptyCleanups', { days: FormatService.integer(cleanupPeriodDays) })
          }}</strong>
          <span>{{ t('overviewPage.history.emptyCleanupsHint') }}</span>
        </div>
      </template>

      <template v-else>
        <div v-if="diskSummary" class="summary">
          <strong class="summary-value">{{ ByteSizeService.diskCapacity(diskSummary.latestFreeBytes) }}</strong>
          <span>{{ t('overviewPage.history.available') }}</span>
          <span>{{ diskDelta }}</span>
        </div>
        <MdOverviewChart
          v-if="diskSummary"
          kind="line"
          :points="diskPoints"
          :start-ms="diskStartMs"
          :end-ms="nowMs"
          :format-value="formatBytes"
          :format-tick="diskTick"
          :label="t('overviewPage.history.diskSpaceChart')"
        />
        <div v-else class="empty">
          <strong>{{ t(diskSpaceLoaded ? 'overviewPage.history.emptyDisk' : 'overviewPage.history.loading') }}</strong>
          <span v-if="diskSpaceLoaded">{{ t('overviewPage.history.emptyDiskHint') }}</span>
        </div>
      </template>
    </div>
  </MdOverviewCard>
</template>

<style scoped>
@reference "@assets/main.css";
.toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px 16px;
}
.tabs,
.periods,
.controls {
  display: flex;
  align-items: center;
  gap: 4px;
}
.controls {
  flex-wrap: wrap;
  gap: 4px 14px;
}
.tab,
.period {
  position: relative;
  padding: 6px 8px;
  cursor: pointer;
  border-radius: 6px;
  @apply text-muted-foreground transition-colors;
  font-size: 13px;
}
.tab {
  font-weight: 500;
}
.tab:hover,
.period:hover {
  @apply text-foreground;
}
.tab.active,
.period.active {
  @apply text-primary-text;
  font-weight: 600;
}
.tab.active::after,
.period.active::after {
  position: absolute;
  right: 8px;
  bottom: 0;
  left: 8px;
  height: 2px;
  border-radius: 1px;
  @apply bg-primary;
  content: '';
}
.tab:focus-visible,
.period:focus-visible,
.history-link:focus-visible {
  outline: none;
  @apply ring-2 ring-ring/40;
}
.history-link {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 4px 6px;
  cursor: pointer;
  border-radius: 6px;
  @apply text-muted-foreground;
  font-size: 13px;
}
.history-link:hover {
  background: var(--result-hover);
  @apply text-foreground;
}
.volume {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  @apply text-muted-foreground;
  font-size: 13px;
}
.panel {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 12px;
}
.summary {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 4px 14px;
  @apply text-muted-foreground;
  font-size: 13px;
}
.summary-value {
  @apply text-primary-text;
  font-size: 22px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
}
.empty {
  display: flex;
  min-height: 120px;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  text-align: center;
  @apply text-muted-foreground;
  font-size: 13px;
}
.empty strong {
  @apply text-foreground;
  font-size: 14px;
  font-weight: 500;
}
</style>
