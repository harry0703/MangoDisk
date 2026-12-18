<script setup lang="ts">
import { computed, ref } from 'vue';

import MdIconChartSeries from '@/components/icons/md-icon-chart-series.vue';
import { axisTicks, barGeometry, lineGeometry, nearestIndex } from '@/lib/utils/overview/chart-geometry';

export interface OverviewChartPoint {
  atMs: number;
  value: number;
  /** Tooltip heading, already localized by the owner. */
  label: string;
}

const props = defineProps<{
  kind: 'bars' | 'line';
  points: readonly OverviewChartPoint[];
  startMs: number;
  endMs: number;
  formatValue: (value: number) => string;
  formatTick: (timestampMs: number) => string;
  label: string;
}>();

const active = ref<number | null>(null);
const maxValue = computed(() => Math.max(0, ...props.points.map(point => point.value)));
// Free-space curves rarely touch zero, so a little headroom keeps the line off the top gridline.
const scaleMax = computed(() => (props.kind === 'line' ? maxValue.value * 1.05 : maxValue.value));
const ticks = computed(() => axisTicks(scaleMax.value));
const geometry = computed(() =>
  props.kind === 'bars'
    ? {
        bars: barGeometry(
          props.points.map(point => point.value),
          scaleMax.value
        ),
        line: '',
        area: '',
      }
    : {
        bars: undefined,
        ...lineGeometry(
          props.points.map(point => ({ atMs: point.atMs, value: point.value })),
          props.startMs,
          props.endMs,
          scaleMax.value
        ),
      }
);
const positions = computed<{ x: number; y: number }[]>(() => {
  if (props.kind === 'bars') {
    const slot = 100 / Math.max(1, props.points.length);
    return props.points.map((point, index) => ({
      x: (index + 0.5) * slot,
      y: 100 - (scaleMax.value > 0 ? (point.value / scaleMax.value) * 100 : 0),
    }));
  }
  return lineGeometry(
    props.points.map(point => ({ atMs: point.atMs, value: point.value })),
    props.startMs,
    props.endMs,
    scaleMax.value
  ).points;
});
const activePoint = computed(() => (active.value === null ? null : (props.points[active.value] ?? null)));
const activePosition = computed(() => (active.value === null ? null : (positions.value[active.value] ?? null)));
const middleMs = computed(() => props.startMs + (props.endMs - props.startMs) / 2);
// Keep the tooltip inside the plot near both edges.
const tooltipAnchor = computed(() => {
  const x = activePosition.value?.x ?? 0;
  return x < 15 ? 'start' : x > 85 ? 'end' : 'middle';
});

function track(event: PointerEvent) {
  const plot = event.currentTarget as HTMLElement;
  const box = plot.getBoundingClientRect();
  if (box.width <= 0) return;
  const index = nearestIndex(
    positions.value.map(position => position.x),
    ((event.clientX - box.left) / box.width) * 100
  );
  active.value = index >= 0 ? index : null;
}
</script>

<template>
  <div class="chart">
    <div class="y-axis" aria-hidden="true">
      <span v-for="tick in [...ticks].reverse()" :key="tick">{{ formatValue(tick) }}</span>
    </div>
    <div class="plot-column">
      <div
        class="plot"
        role="img"
        :aria-label="label"
        @pointermove="track"
        @pointerdown="track"
        @pointerleave="active = null"
      >
        <span class="gridline gridline--top" aria-hidden="true" />
        <span class="gridline gridline--middle" aria-hidden="true" />
        <span class="gridline gridline--bottom" aria-hidden="true" />
        <MdIconChartSeries
          class="series"
          :bars="geometry.bars"
          :line="geometry.line"
          :area="geometry.area"
          :active-index="active"
        />
        <template v-if="activePoint && activePosition">
          <span
            v-if="kind === 'line'"
            class="marker"
            :style="{ left: `${activePosition.x}%`, top: `${activePosition.y}%` }"
            aria-hidden="true"
          />
          <div
            class="tooltip"
            :class="`tooltip--${tooltipAnchor}`"
            :style="{ left: `${activePosition.x}%` }"
            role="status"
          >
            <strong>{{ formatValue(activePoint.value) }}</strong>
            <span>{{ activePoint.label }}</span>
          </div>
        </template>
      </div>
      <div class="x-axis" aria-hidden="true">
        <span>{{ formatTick(startMs) }}</span>
        <span>{{ formatTick(middleMs) }}</span>
        <span>{{ formatTick(endMs) }}</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
@reference "@assets/main.css";
.chart {
  display: grid;
  min-width: 0;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 10px;
}
.y-axis {
  display: flex;
  /* The last row is the x-axis; keep the labels aligned with the gridlines. */
  height: 168px;
  flex-direction: column;
  justify-content: space-between;
  @apply text-muted-foreground;
  font-size: 11px;
  font-variant-numeric: tabular-nums;
  line-height: 1;
  text-align: right;
  white-space: nowrap;
}
.plot-column {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 6px;
}
.plot {
  position: relative;
  height: 168px;
  cursor: crosshair;
  touch-action: none;
}
.gridline {
  position: absolute;
  right: 0;
  left: 0;
  height: 0;
  border-top: 1px solid var(--border);
}
.gridline--top {
  top: 0;
}
.gridline--middle {
  top: 50%;
}
.gridline--bottom {
  bottom: 0;
}
.series {
  position: absolute;
  inset: 0;
}
.marker {
  position: absolute;
  width: 9px;
  height: 9px;
  border: 2px solid var(--card);
  border-radius: 50%;
  background: var(--primary);
  pointer-events: none;
  transform: translate(-50%, -50%);
}
.tooltip {
  position: absolute;
  top: 6px;
  z-index: 2;
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 6px 9px;
  @apply rounded-md border border-border bg-popover text-popover-foreground;
  box-shadow: 0 4px 14px var(--shadow-subtle);
  font-size: 11px;
  line-height: 1.3;
  pointer-events: none;
  white-space: nowrap;
}
.tooltip strong {
  font-size: 12px;
}
.tooltip span {
  @apply text-muted-foreground;
}
.tooltip--middle {
  transform: translateX(-50%);
}
.tooltip--start {
  transform: translateX(-12px);
}
.tooltip--end {
  transform: translateX(calc(-100% + 12px));
}
.x-axis {
  display: flex;
  justify-content: space-between;
  @apply text-muted-foreground;
  font-size: 11px;
  line-height: 1.2;
}
.x-axis span:nth-child(2) {
  text-align: center;
}
@container overview-card (max-width: 520px) {
  .plot,
  .y-axis {
    height: 132px;
  }
}
</style>
