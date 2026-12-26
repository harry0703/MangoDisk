<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import MdEmptyState from '@/components/custom/md-empty-state.vue';
import MdInlineNotice from '@/components/custom/md-inline-notice.vue';
import MdPageShell from '@/components/custom/md-page-shell.vue';
import MdSpinner from '@/components/custom/md-spinner.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import { FileManagerService } from '@/lib/services/filesystem/file-manager-service';
import { FolderSelectionService } from '@/lib/services/storage/folder-selection-service';
import { FormatService } from '@/lib/services/presentation/format-service';
import { OperatingSystemService } from '@/lib/services/settings/operating-system-service';
import { groupHoldersByApplication } from '@/lib/utils/filesystem/open-file-holders';
import { useAppStore } from '@/stores/app-store';
import { useOpenFileHoldersStore } from '@/stores/open-file-holders-store';

import MdOpenFileApplicationRow from './components/md-open-file-application-row.vue';

const { t } = useI18n({ useScope: 'global' });
const store = useOpenFileHoldersStore();
const app = useAppStore();

// The lookup is backed by `lsof`, which exists only on macOS.
const supported = OperatingSystemService.isMacOs();
const expanded = ref<ReadonlySet<string>>(new Set());
const applications = computed(() => groupHoldersByApplication(store.result?.holders ?? []));
const totals = computed(() => ({
  applications: applications.value.length,
  processes: store.result?.holders.length ?? 0,
  files: applications.value.reduce((total, application) => total + application.openFileCount, 0),
}));

async function chooseFolder() {
  try {
    const [selected] = await FolderSelectionService.select(false, t('openFileHolders.chooseFolder'));
    if (selected) await store.find(selected);
  } catch (error) {
    app.reportError(error);
  }
}

function toggle(key: string) {
  const next = new Set(expanded.value);
  if (!next.delete(key)) next.add(key);
  expanded.value = next;
}

async function reveal(path: string) {
  try {
    await FileManagerService.reveal(path);
  } catch (error) {
    app.reportError(error);
  }
}
</script>

<template>
  <MdPageShell :title="t('openFileHolders.title')" :subtitle="t('openFileHolders.subtitle')">
    <MdEmptyState
      v-if="!supported"
      :icon-name="ICON_NAMES.fileSearch"
      :title="t('openFileHolders.unavailableTitle')"
      :description="t('openFileHolders.unavailableDescription')"
    />
    <template v-else>
      <form class="flex items-center gap-2 pb-3" @submit.prevent="store.find(store.path)">
        <Input
          v-model="store.path"
          class="min-w-0 flex-1"
          :placeholder="t('openFileHolders.pathPlaceholder')"
          :aria-label="t('openFileHolders.pathLabel')"
          spellcheck="false"
          autocomplete="off"
        />
        <Button variant="outline" type="button" :disabled="store.searching" @click="chooseFolder">
          <MdIcon :name="ICON_NAMES.folderOpen" :size="16" />
          {{ t('openFileHolders.chooseFolder') }}
        </Button>
        <Button type="submit" :disabled="store.searching || !store.path.trim()">
          <MdIcon :name="store.result ? ICON_NAMES.refresh : ICON_NAMES.search" :size="16" />
          {{ t(store.result ? 'openFileHolders.searchAgain' : 'openFileHolders.find') }}
        </Button>
      </form>

      <div
        v-if="store.searching && !store.result"
        class="flex items-center gap-2 py-10 text-muted-foreground"
        role="status"
      >
        <MdSpinner />
        {{ t('openFileHolders.searching') }}
      </div>

      <MdEmptyState
        v-else-if="!store.result"
        :icon-name="ICON_NAMES.fileSearch"
        :title="t('openFileHolders.idleTitle')"
        :description="t('openFileHolders.idleDescription')"
      />

      <template v-else>
        <MdEmptyState
          v-if="!applications.length"
          :icon-name="ICON_NAMES.fileSearch"
          :title="t('openFileHolders.emptyTitle')"
          :description="t('openFileHolders.emptyDescription')"
        />
        <template v-else>
          <div class="flex flex-wrap items-center justify-between gap-2 pb-2" :aria-busy="store.searching">
            <span class="text-sm text-muted-foreground">
              {{
                t('openFileHolders.summary', {
                  applications: FormatService.integer(totals.applications),
                  processes: FormatService.integer(totals.processes),
                  files: FormatService.integer(totals.files),
                })
              }}
            </span>
            <span class="min-w-0 truncate text-xs text-muted-foreground">
              {{ t('openFileHolders.holdingPath', { path: store.result.path }) }}
            </span>
          </div>
          <MdInlineNotice class="mb-3" tone="info">{{ t('openFileHolders.visibilityNotice') }}</MdInlineNotice>
          <ul class="m-0 flex list-none flex-col gap-1.5 p-0">
            <MdOpenFileApplicationRow
              v-for="application in applications"
              :key="application.key"
              :application="application"
              :expanded="expanded.has(application.key)"
              @toggle="toggle(application.key)"
              @reveal="reveal"
            />
          </ul>
        </template>
      </template>
    </template>
  </MdPageShell>
</template>
