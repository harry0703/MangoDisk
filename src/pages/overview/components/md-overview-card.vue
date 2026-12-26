<script setup lang="ts">
defineProps<{ title: string; hideHeader?: boolean }>();
</script>

<template>
  <section class="overview-card" :aria-label="title">
    <header v-if="!hideHeader" class="card-header">
      <h2 class="card-title">{{ title }}</h2>
      <div v-if="$slots.actions" class="card-actions"><slot name="actions" /></div>
    </header>
    <slot />
  </section>
</template>

<style scoped>
@reference "@assets/main.css";
.overview-card {
  /* Cards adapt to their own width, not the window, so they stay readable beside a collapsed or expanded sidebar. */
  container: overview-card / inline-size;
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 12px;
  padding: 14px 18px 16px;
  @apply rounded-xl border border-border bg-card text-card-foreground;
}
.card-header {
  display: flex;
  min-height: 28px;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.card-title {
  margin: 0;
  min-width: 0;
  overflow: hidden;
  font-size: 14px;
  font-weight: 600;
  line-height: 1.3;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.card-actions {
  display: flex;
  flex: none;
  align-items: center;
  gap: 6px;
}
</style>
