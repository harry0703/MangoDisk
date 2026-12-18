<script setup lang="ts">
// Geometry is supplied by the owning chart; this component only paints it.
defineProps<{
  bars?: { x: number; width: number; height: number }[];
  line?: string;
  area?: string;
  activeIndex?: number | null;
}>();
</script>

<template>
  <svg class="chart-series" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <rect
      v-for="(bar, index) in bars ?? []"
      :key="index"
      class="chart-bar"
      :class="{ 'chart-bar--active': activeIndex === index }"
      :x="bar.x"
      :y="100 - bar.height"
      :width="bar.width"
      :height="bar.height"
    />
    <path v-if="area" class="chart-area" :d="area" />
    <path v-if="line" class="chart-line" :d="line" vector-effect="non-scaling-stroke" />
  </svg>
</template>

<style scoped>
.chart-series {
  display: block;
  width: 100%;
  height: 100%;
  overflow: visible;
}
.chart-bar {
  fill: var(--primary);
  opacity: 0.72;
}
.chart-bar--active {
  opacity: 1;
}
.chart-area {
  fill: var(--primary);
  opacity: 0.12;
}
.chart-line {
  fill: none;
  stroke: var(--primary);
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
