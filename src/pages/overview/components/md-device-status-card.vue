<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdIconAction from '@/components/custom/md-icon-action.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { EMPTY_DISPLAY_TEXT, ICON_NAMES, type IconName } from '@/lib/models/presentation/ui';
import type { MetricLevel, OverviewMetricId } from '@/lib/models/overview/overview';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { metricLevel } from '@/lib/utils/overview/metric-level';
import type { OverviewReadings } from '@/lib/utils/overview/overview-readings';

import MdOverviewCard from './md-overview-card.vue';

const props = defineProps<{ readings: OverviewReadings }>();
const emit = defineEmits<{ select: [metric: OverviewMetricId]; openPanel: [] }>();
const { t } = useI18n({ useScope: 'global' });

// A 120 °C scale leaves a thermal-throttling reading visibly short of full.
const TEMPERATURE_SCALE_CELSIUS = 120;

interface MetricView {
  id: OverviewMetricId;
  icon: IconName;
  label: string;
  text: string;
  level: MetricLevel;
  fill: number;
}

function percentMetric(id: 'cpu' | 'memory' | 'gpu', icon: IconName, label: string, value: number | null): MetricView {
  return {
    id,
    icon,
    label,
    text: value === null ? EMPTY_DISPLAY_TEXT : `${Math.round(value)}%`,
    level: metricLevel(id, value),
    fill: value === null ? 0 : Math.max(0, Math.min(100, value)),
  };
}

const metrics = computed<MetricView[]>(() => {
  const temperature = props.readings.cpuTemperatureCelsius;
  return [
    percentMetric('cpu', ICON_NAMES.cpu, t('systemStatus.cpuShort'), props.readings.cpuPercent),
    percentMetric('memory', ICON_NAMES.memory, t('overviewPage.memory'), props.readings.memoryPercent),
    percentMetric('gpu', ICON_NAMES.gpu, t('systemStatus.gpu'), props.readings.gpuPercent),
    {
      id: 'cpuTemperature',
      icon: ICON_NAMES.thermometer,
      label: t('overviewPage.deviceStatus.cpuTemperature'),
      text: temperature === null ? EMPTY_DISPLAY_TEXT : `${Math.round(temperature)}°C`,
      level: metricLevel('cpuTemperature', temperature),
      fill: temperature === null ? 0 : Math.max(0, Math.min(100, (temperature / TEMPERATURE_SCALE_CELSIUS) * 100)),
    },
  ];
});

function rate(bytesPerSecond: number | null): string {
  return bytesPerSecond === null ? EMPTY_DISPLAY_TEXT : `${ByteSizeService.bytes(bytesPerSecond)}/s`;
}

const rows = computed(() => [
  {
    id: 'network' as const,
    icon: ICON_NAMES.network,
    name: props.readings.networkName ?? t('systemStatus.network'),
    firstLabel: t('systemStatus.upload'),
    first: rate(props.readings.uploadBytesPerSecond),
    secondLabel: t('systemStatus.download'),
    second: rate(props.readings.downloadBytesPerSecond),
  },
  {
    id: 'disk' as const,
    icon: ICON_NAMES.hardDrive,
    name: t('systemStatus.disk'),
    firstLabel: t('overviewPage.deviceStatus.read'),
    first: rate(props.readings.diskReadBytesPerSecond),
    secondLabel: t('overviewPage.deviceStatus.write'),
    second: rate(props.readings.diskWriteBytesPerSecond),
  },
]);
</script>

<template>
  <MdOverviewCard :title="t('overviewPage.deviceStatus.title')">
    <template #actions>
      <MdIconAction variant="ghost" :label="t('overviewPage.deviceStatus.openPanel')" @click="emit('openPanel')">
        <MdIcon :name="ICON_NAMES.external" :size="16" />
      </MdIconAction>
    </template>

    <div class="metric-grid">
      <button
        v-for="metric in metrics"
        :key="metric.id"
        type="button"
        class="metric"
        :aria-label="t('overviewPage.deviceStatus.showDetails', { metric: metric.label })"
        @click="emit('select', metric.id)"
      >
        <span class="metric-label"><MdIcon :name="metric.icon" :size="15" aria-hidden="true" />{{ metric.label }}</span>
        <strong class="metric-value" :class="`level-${metric.level}`">{{ metric.text }}</strong>
        <span class="metric-bar" aria-hidden="true"
          ><i :class="`level-${metric.level}`" :style="{ width: `${metric.fill}%` }"
        /></span>
      </button>
    </div>

    <div class="rate-grid">
      <button
        v-for="row in rows"
        :key="row.id"
        type="button"
        class="rate-row"
        :aria-label="t('overviewPage.deviceStatus.showDetails', { metric: row.name })"
        @click="emit('select', row.id)"
      >
        <span class="rate-name"
          ><MdIcon :name="row.icon" :size="15" aria-hidden="true" /><span>{{ row.name }}</span></span
        >
        <span class="rate-label">{{ row.firstLabel }}</span>
        <span class="rate-value">{{ row.first }}</span>
        <span class="rate-label">{{ row.secondLabel }}</span>
        <span class="rate-value">{{ row.second }}</span>
      </button>
    </div>
  </MdOverviewCard>
</template>

<style scoped>
@reference "@assets/main.css";
button {
  cursor: pointer;
  text-align: start;
}
button:focus-visible {
  outline: none;
  @apply ring-2 ring-ring/40;
}
.metric-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 6px 10px;
}
@container overview-card (min-width: 540px) {
  .metric-grid {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}
.metric {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 2px;
  padding: 6px 8px;
  border-radius: 8px;
  transition: background-color 0.16s ease;
}
.metric:hover,
.rate-row:hover {
  background: var(--result-hover);
}
.metric-label {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 6px;
  @apply text-muted-foreground;
  font-size: 12px;
  white-space: nowrap;
}
.metric-label span,
.rate-name span {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}
.metric-value {
  font-size: 26px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  line-height: 1.2;
}
.metric-bar {
  display: block;
  height: 3px;
  overflow: hidden;
  border-radius: 2px;
  background: var(--muted);
}
.metric-bar i {
  display: block;
  height: 100%;
  border-radius: 2px;
  transition: width 0.4s ease;
}
.metric-value.level-normal {
  color: var(--success-foreground);
}
.metric-value.level-high {
  color: var(--usage-warning);
}
.metric-value.level-critical {
  @apply text-destructive-text;
}
.metric-bar i.level-normal {
  background: var(--success);
}
.metric-bar i.level-high {
  background: var(--usage-warning);
}
.metric-bar i.level-critical {
  @apply bg-destructive;
}
.rate-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto auto auto auto;
  gap: 2px 14px;
  padding-top: 8px;
  border-top: 1px solid var(--border);
}
.rate-row {
  display: grid;
  grid-column: 1 / -1;
  grid-template-columns: subgrid;
  align-items: center;
  padding: 4px 8px;
  border-radius: 8px;
  font-size: 12px;
  transition: background-color 0.16s ease;
}
.rate-name {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 6px;
  @apply text-muted-foreground;
}
.rate-label {
  @apply text-muted-foreground;
}
.rate-value {
  font-variant-numeric: tabular-nums;
  text-align: end;
  white-space: nowrap;
}
@container overview-card (max-width: 330px) {
  .rate-grid {
    column-gap: 8px;
  }
  .rate-label {
    display: none;
  }
}
</style>
