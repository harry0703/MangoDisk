<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdIconAction from '@/components/custom/md-icon-action.vue';
import MdSpinner from '@/components/custom/md-spinner.vue';
import MdTooltip from '@/components/custom/md-tooltip.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { Button } from '@/components/ui/button';
import type { CleanupScanResult } from '@/lib/models/cleanup/cleanup';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import { FormatService } from '@/lib/services/presentation/format-service';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { recommendedBytes } from '@/lib/utils/cleanup/cleanup-rule-selection';

import MdOverviewCard from './md-overview-card.vue';

const props = defineProps<{ scan: CleanupScanResult | null; scanning: boolean }>();
const emit = defineEmits<{ open: []; scan: [] }>();
const { t } = useI18n({ useScope: 'global' });

const reclaimable = computed(() => (props.scan ? recommendedBytes(props.scan.rules) : null));
const detail = computed(() =>
  props.scan
    ? t('overviewPage.cleanup.checkedAt', {
        volume: props.scan.disk.name,
        time: FormatService.dateTime(props.scan.scannedAtMs),
      })
    : ''
);
</script>

<template>
  <MdOverviewCard :title="t('overviewPage.cleanup.title')">
    <template #actions>
      <MdTooltip :text="t('overviewPage.cleanup.hint')" multiline>
        <button type="button" class="info" :aria-label="t('overviewPage.cleanup.about')">
          <MdIcon :name="ICON_NAMES.info" :size="16" />
        </button>
      </MdTooltip>
    </template>

    <div class="body">
      <div class="figures">
        <span class="label">{{ t('overviewPage.cleanup.recommended') }}</span>
        <strong v-if="reclaimable !== null" class="amount">{{ ByteSizeService.diskCapacity(reclaimable) }}</strong>
        <strong v-else class="amount amount--empty">{{ t('overviewPage.cleanup.notChecked') }}</strong>
        <span v-if="detail" class="detail">{{ detail }}</span>
      </div>
      <span class="illustration" aria-hidden="true"
        ><MdIcon :name="ICON_NAMES.deepCleanup" :size="40" :stroke-width="1.5"
      /></span>
    </div>

    <div class="actions">
      <button type="button" class="link" @click="emit('open')">
        {{ t('overviewPage.cleanup.checkAndClean')
        }}<MdIcon :name="ICON_NAMES.chevronRight" :size="14" aria-hidden="true" />
      </button>
      <MdSpinner v-if="scanning" size="small" class="spinner" />
      <MdIconAction v-else-if="scan" variant="ghost" :label="t('overviewPage.cleanup.rescan')" @click="emit('scan')">
        <MdIcon :name="ICON_NAMES.refresh" :size="16" />
      </MdIconAction>
      <Button v-else type="button" variant="outline" size="sm" @click="emit('scan')">
        {{ t('overviewPage.cleanup.scan') }}
      </Button>
    </div>
  </MdOverviewCard>
</template>

<style scoped>
@reference "@assets/main.css";
.info {
  display: grid;
  width: 28px;
  height: 28px;
  cursor: pointer;
  place-items: center;
  border-radius: 8px;
  @apply text-muted-foreground transition-colors;
}
.info:hover {
  @apply bg-muted/75 text-foreground;
}
.info:focus-visible {
  outline: none;
  @apply ring-2 ring-ring/40;
}
.body {
  display: flex;
  flex: 1;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}
.figures {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 6px;
}
.label,
.detail {
  @apply text-muted-foreground;
  font-size: 13px;
}
.amount {
  @apply text-primary-text;
  font-size: 30px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  line-height: 1.25;
}
.amount--empty {
  @apply text-muted-foreground;
  font-size: 18px;
  font-weight: 500;
}
.illustration {
  display: grid;
  width: 76px;
  height: 76px;
  flex: none;
  place-items: center;
  border-radius: 50%;
  background: var(--surface-primary-subtle);
  @apply text-primary-text;
}
@container overview-card (max-width: 360px) {
  .illustration {
    display: none;
  }
}
.actions {
  display: flex;
  min-height: 32px;
  align-items: center;
  gap: 12px;
}
.link {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 4px 6px;
  cursor: pointer;
  border-radius: 6px;
  @apply text-primary-text;
  font-size: 13px;
  font-weight: 600;
}
.link:hover {
  background: var(--result-hover);
}
.link:focus-visible {
  outline: none;
  @apply ring-2 ring-ring/40;
}
.spinner {
  @apply text-muted-foreground;
}
</style>
