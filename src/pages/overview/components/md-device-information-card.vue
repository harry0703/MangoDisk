<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdCopyButton from '@/components/custom/md-copy-button.vue';
import { EMPTY_DISPLAY_TEXT } from '@/lib/models/presentation/ui';
import type { DeviceRow } from '@/lib/utils/overview/device-rows';
import { deviceRowsText } from '@/lib/utils/overview/device-rows';

import MdOverviewCard from './md-overview-card.vue';

const props = defineProps<{ rows: DeviceRow[] }>();
const { t } = useI18n({ useScope: 'global' });
const copyText = computed(() => deviceRowsText(props.rows));
</script>

<template>
  <MdOverviewCard :title="t('overviewPage.deviceInformation.title')">
    <template #actions>
      <MdCopyButton :text="copyText" />
    </template>
    <dl class="rows">
      <div v-for="row in rows" :key="row.id" class="row">
        <dt>{{ row.label }}</dt>
        <dd :class="{ unavailable: !row.value }">{{ row.value ?? EMPTY_DISPLAY_TEXT }}</dd>
      </div>
    </dl>
  </MdOverviewCard>
</template>

<style scoped>
@reference "@assets/main.css";
.rows {
  display: flex;
  margin: 0;
  flex-direction: column;
  gap: 7px;
}
.row {
  display: grid;
  grid-template-columns: minmax(84px, 30%) minmax(0, 1fr);
  gap: 12px;
  font-size: 13px;
  line-height: 1.4;
}
dt {
  @apply text-muted-foreground;
}
dd {
  margin: 0;
  min-width: 0;
  overflow-wrap: anywhere;
}
dd.unavailable {
  @apply text-muted-foreground;
}
</style>
