<script setup lang="ts">
import { useI18n } from 'vue-i18n';

import MdStatusBadge from '@/components/custom/md-status-badge.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { Button } from '@/components/ui/button';
import type { AgentRootKind, StaleAgentSession } from '@/lib/models/system-resources/stale-agent-sessions';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { FormatService } from '@/lib/services/presentation/format-service';
import { ageInDays } from '@/lib/utils/system-resources/stale-agent-sessions';

defineProps<{ session: StaleAgentSession; expanded: boolean; busy: boolean }>();
const emit = defineEmits<{ toggle: []; terminate: [] }>();
const { t } = useI18n({ useScope: 'global' });

// Literal keys keep every message discoverable by the locale usage check.
const KIND_KEYS: Record<AgentRootKind, string> = {
  claude: 'staleAgentSessions.kind.claude',
  codex: 'staleAgentSessions.kind.codex',
  gemini: 'staleAgentSessions.kind.gemini',
  aider: 'staleAgentSessions.kind.aider',
  opencode: 'staleAgentSessions.kind.opencode',
  cursorAgent: 'staleAgentSessions.kind.cursorAgent',
  mcpServer: 'staleAgentSessions.kind.mcpServer',
};
</script>

<template>
  <li class="overflow-hidden rounded-lg border border-border">
    <div class="flex items-center gap-3 px-3 py-2">
      <button
        type="button"
        class="flex min-w-0 flex-1 items-center gap-3 rounded-md text-left focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
        :aria-expanded="expanded"
        :aria-controls="`stale-session-${session.rootPid}`"
        @click="emit('toggle')"
      >
        <MdIcon
          class="shrink-0 text-muted-foreground"
          :name="expanded ? ICON_NAMES.chevronUp : ICON_NAMES.chevronDown"
          :size="14"
        />
        <span class="flex min-w-0 flex-1 flex-col gap-1">
          <span class="flex flex-wrap items-center gap-2">
            <MdStatusBadge size="compact" tone="primary">{{ t(KIND_KEYS[session.kind]) }}</MdStatusBadge>
            <MdStatusBadge size="compact">
              {{ t('staleAgentSessions.age', { days: FormatService.integer(ageInDays(session.ageSeconds)) }) }}
            </MdStatusBadge>
            <MdStatusBadge size="compact">
              {{ t('staleAgentSessions.children', { count: FormatService.integer(session.childCount) }) }}
            </MdStatusBadge>
            <MdStatusBadge size="compact">{{ ByteSizeService.memory(session.residentBytes) }}</MdStatusBadge>
            <MdStatusBadge size="compact">{{ t('staleAgentSessions.pid', { pid: session.rootPid }) }}</MdStatusBadge>
          </span>
          <span class="truncate font-mono text-xs text-muted-foreground">{{ session.command }}</span>
        </span>
      </button>
      <Button variant="outline" type="button" size="sm" :disabled="busy" @click="emit('terminate')">
        {{ t('staleAgentSessions.terminate') }}
      </Button>
    </div>

    <ul v-if="expanded" :id="`stale-session-${session.rootPid}`" class="m-0 list-none border-t border-border p-0">
      <li
        v-for="process in session.processes"
        :key="process.pid"
        class="px-3 py-2 not-last:border-b not-last:border-border"
        :style="{ paddingInlineStart: `${12 + process.depth * 16}px` }"
      >
        <div class="flex flex-wrap items-center gap-2">
          <span class="text-sm font-medium">{{ process.name }}</span>
          <MdStatusBadge size="compact">{{ t('staleAgentSessions.pid', { pid: process.pid }) }}</MdStatusBadge>
          <MdStatusBadge size="compact">{{ ByteSizeService.memory(process.residentBytes) }}</MdStatusBadge>
        </div>
        <p class="m-0 mt-0.5 truncate font-mono text-xs text-muted-foreground">{{ process.command }}</p>
      </li>
    </ul>
  </li>
</template>
