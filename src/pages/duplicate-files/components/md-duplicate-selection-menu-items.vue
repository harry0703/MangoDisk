<script setup lang="ts">
import {
  ContextMenuPortal,
  ContextMenuSeparator,
  ContextMenuSub,
  ContextMenuSubContent,
  ContextMenuSubTrigger,
} from 'reka-ui';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';

import MdMiddleEllipsis from '@/components/custom/md-middle-ellipsis.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { ContextMenuItem } from '@/components/ui/context-menu';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import { DUPLICATE_KEEPER_RULE_IDS, type DuplicateKeeperRuleId } from '@/lib/models/storage/duplicate-file';
import * as PathUtils from '@/lib/utils/filesystem/path';

const props = defineProps<{
  parentPath: string;
  roots: string[];
  disabled: boolean;
  hasSelection: boolean;
}>();

const emit = defineEmits<{
  selectFolder: [folder: string];
  selectRule: [rule: DuplicateKeeperRuleId];
  invert: [];
}>();

const { t } = useI18n({ useScope: 'global' });
const folders = computed(() => PathUtils.foldersWithinRoots(props.parentPath, props.roots));
</script>

<template>
  <ContextMenuSeparator class="mx-1 my-1 h-px bg-border" />
  <ContextMenuSub>
    <ContextMenuSubTrigger
      class="relative flex cursor-default items-center gap-2 rounded-md px-2.5 py-2 text-sm outline-none select-none focus:bg-accent focus:text-accent-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50 data-[state=open]:bg-accent"
      :disabled="disabled"
    >
      <MdIcon :name="ICON_NAMES.folderOpen" :size="16" />
      <span class="flex-1">{{ t('duplicateFiles.selectionMenu.selectWithin') }}</span>
      <MdIcon :name="ICON_NAMES.chevronRight" :size="14" />
    </ContextMenuSubTrigger>
    <ContextMenuPortal>
      <ContextMenuSubContent
        class="z-50 max-h-80 max-w-[min(420px,calc(100vw-32px))] min-w-44 overflow-y-auto rounded-lg border border-border bg-popover p-1 text-popover-foreground shadow-xl"
        :collision-padding="8"
      >
        <ContextMenuItem v-for="folder in folders" :key="folder" @select="emit('selectFolder', folder)">
          <MdMiddleEllipsis :text="folder" :tail-length="28" :show-tooltip="false" />
        </ContextMenuItem>
      </ContextMenuSubContent>
    </ContextMenuPortal>
  </ContextMenuSub>
  <!-- Keeping the oldest copy selects the newer ones, and the reverse. -->
  <ContextMenuItem :disabled="disabled" @select="emit('selectRule', DUPLICATE_KEEPER_RULE_IDS.oldestModified)">
    <MdIcon :name="ICON_NAMES.clock" :size="16" />
    {{ t('duplicateFiles.selectionMenu.selectNewer') }}
  </ContextMenuItem>
  <ContextMenuItem :disabled="disabled" @select="emit('selectRule', DUPLICATE_KEEPER_RULE_IDS.newestModified)">
    <MdIcon :name="ICON_NAMES.history" :size="16" />
    {{ t('duplicateFiles.selectionMenu.selectOlder') }}
  </ContextMenuItem>
  <ContextMenuItem :disabled="disabled || !hasSelection" @select="emit('invert')">
    <MdIcon :name="ICON_NAMES.refresh" :size="16" />
    {{ t('duplicateFiles.selectionMenu.invert') }}
  </ContextMenuItem>
  <ContextMenuSeparator class="mx-1 my-1 h-px bg-border" />
</template>
