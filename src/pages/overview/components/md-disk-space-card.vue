<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdIcon from '@/components/icons/md-icon.vue';
import type { VolumeInfo } from '@/lib/models/storage/volume';
import { EMPTY_DISPLAY_TEXT, ICON_NAMES } from '@/lib/models/presentation/ui';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';

import MdOverviewCard from './md-overview-card.vue';

const props = defineProps<{ disk: VolumeInfo | null }>();
const emit = defineEmits<{ analyze: [] }>();
const { t } = useI18n({ useScope: 'global' });

const usedPercent = computed(() =>
  props.disk && props.disk.totalBytes > 0 ? Math.min(100, (props.disk.usedBytes / props.disk.totalBytes) * 100) : 0
);
function size(bytes: number | undefined): string {
  return bytes === undefined ? EMPTY_DISPLAY_TEXT : ByteSizeService.diskCapacity(bytes);
}
</script>

<template>
  <MdOverviewCard :title="t('overviewPage.disk.title')">
    <template #actions>
      <span v-if="disk" class="volume">
        <MdIcon :name="ICON_NAMES.hardDrive" :size="16" aria-hidden="true" /><span>{{ disk.name }}</span>
      </span>
    </template>

    <div class="figures">
      <span class="label">{{ t('overviewPage.disk.free') }}</span>
      <strong class="free">{{ size(disk?.availableBytes) }}</strong>
    </div>

    <div class="capacity">
      <div class="capacity-labels">
        <span>{{ t('overviewPage.disk.total', { size: size(disk?.totalBytes) }) }}</span>
        <span>{{ t('overviewPage.disk.used', { size: size(disk?.usedBytes) }) }}</span>
      </div>
      <div
        class="track"
        role="meter"
        :aria-label="t('overviewPage.disk.title')"
        :aria-valuenow="Math.round(usedPercent)"
        aria-valuemin="0"
        aria-valuemax="100"
      >
        <i :style="{ width: `${usedPercent}%` }" />
      </div>
    </div>

    <div class="actions">
      <button type="button" class="link" @click="emit('analyze')">
        {{ t('overviewPage.disk.analysis') }}<MdIcon :name="ICON_NAMES.chevronRight" :size="14" aria-hidden="true" />
      </button>
    </div>
  </MdOverviewCard>
</template>

<style scoped>
@reference "@assets/main.css";
.volume {
  display: inline-flex;
  min-width: 0;
  align-items: center;
  gap: 6px;
  @apply text-muted-foreground;
  font-size: 13px;
}
.volume span {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.figures {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.label {
  @apply text-muted-foreground;
  font-size: 13px;
}
.free {
  font-size: 30px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  line-height: 1.25;
}
.capacity {
  display: flex;
  flex: 1;
  flex-direction: column;
  justify-content: flex-end;
  gap: 8px;
}
.capacity-labels {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  @apply text-muted-foreground;
  font-size: 13px;
  font-variant-numeric: tabular-nums;
}
.track {
  height: 8px;
  overflow: hidden;
  border-radius: 4px;
  background: var(--muted);
}
.track i {
  display: block;
  height: 100%;
  border-radius: 4px;
  @apply bg-primary;
}
.actions {
  display: flex;
  min-height: 32px;
  align-items: center;
  justify-content: flex-end;
}
.link {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 4px 6px;
  cursor: pointer;
  border-radius: 6px;
  @apply text-muted-foreground;
  font-size: 13px;
}
.link:hover {
  background: var(--result-hover);
  @apply text-foreground;
}
.link:focus-visible {
  outline: none;
  @apply ring-2 ring-ring/40;
}
</style>
