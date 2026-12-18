<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';

import MdConfirmDialog from '@/components/custom/md-confirm-dialog.vue';
import MdEmptyState from '@/components/custom/md-empty-state.vue';
import MdInlineNotice from '@/components/custom/md-inline-notice.vue';
import MdPageShell from '@/components/custom/md-page-shell.vue';
import MdSpinner from '@/components/custom/md-spinner.vue';
import MdStatusBadge from '@/components/custom/md-status-badge.vue';
import MdIcon from '@/components/icons/md-icon.vue';
import { Button } from '@/components/ui/button';
import type { ProcessTerminationOutcome, StaleAgentSession } from '@/lib/models/system-resources/stale-agent-sessions';
import { ICON_NAMES } from '@/lib/models/presentation/ui';
import { ByteSizeService } from '@/lib/services/settings/byte-size-service';
import { FormatService } from '@/lib/services/presentation/format-service';
import { useStaleAgentSessionsStore } from '@/stores/stale-agent-sessions-store';

import MdStaleAgentSessionRow from './components/md-stale-agent-session-row.vue';

const { t } = useI18n({ useScope: 'global' });
const store = useStaleAgentSessionsStore();

// Literal keys keep every message discoverable by the locale usage check.
const OUTCOME_KEYS: Record<ProcessTerminationOutcome, string> = {
  terminated: 'staleAgentSessions.outcome.terminated',
  killed: 'staleAgentSessions.outcome.killed',
  alreadyExited: 'staleAgentSessions.outcome.alreadyExited',
  identityChanged: 'staleAgentSessions.outcome.identityChanged',
  failed: 'staleAgentSessions.outcome.failed',
  stillRunning: 'staleAgentSessions.outcome.stillRunning',
};

const pending = ref<StaleAgentSession | null>(null);
const expanded = ref<ReadonlySet<number>>(new Set());
const confirmOpen = computed({
  get: () => pending.value !== null,
  set: open => {
    if (!open) pending.value = null;
  },
});
const sessions = computed(() => store.result?.sessions ?? []);
const totals = computed(() => ({
  sessions: sessions.value.length,
  processes: sessions.value.reduce((total, session) => total + session.processes.length, 0),
  memory: ByteSizeService.memory(sessions.value.reduce((total, session) => total + session.residentBytes, 0)),
}));

async function confirmTerminate() {
  const session = pending.value;
  pending.value = null;
  if (session) await store.terminate(session);
}

function toggle(rootPid: number) {
  const next = new Set(expanded.value);
  if (!next.delete(rootPid)) next.add(rootPid);
  expanded.value = next;
}
</script>

<template>
  <MdPageShell :title="t('staleAgentSessions.title')" :subtitle="t('staleAgentSessions.subtitle')">
    <template #actions>
      <Button
        v-if="store.result?.supported"
        variant="outline"
        type="button"
        :disabled="store.busy"
        @click="store.scan()"
      >
        <MdIcon :name="ICON_NAMES.refresh" :size="16" />
        {{ t('staleAgentSessions.rescan') }}
      </Button>
    </template>

    <MdInlineNotice
      v-if="store.termination"
      class="mb-3"
      :tone="store.termination.status === 'completed' ? 'success' : 'warning'"
      role="status"
      :title="
        t(
          store.termination.status === 'completed'
            ? 'staleAgentSessions.resultCompleted'
            : 'staleAgentSessions.resultPartial'
        )
      "
    >
      <ul class="m-0 flex list-none flex-col gap-0.5 p-0 text-sm">
        <li v-for="process in store.termination.processes" :key="process.pid" class="flex flex-wrap items-center gap-2">
          <span class="font-medium">{{ process.name }}</span>
          <MdStatusBadge size="compact">{{ t('staleAgentSessions.pid', { pid: process.pid }) }}</MdStatusBadge>
          <span class="text-muted-foreground">{{ t(OUTCOME_KEYS[process.outcome]) }}</span>
        </li>
      </ul>
    </MdInlineNotice>

    <div
      v-if="store.scanning && !store.result"
      class="flex items-center gap-2 py-10 text-muted-foreground"
      role="status"
    >
      <MdSpinner />
      {{ t('staleAgentSessions.scanning') }}
    </div>

    <MdEmptyState
      v-else-if="!store.result"
      :icon-name="ICON_NAMES.process"
      :title="t('staleAgentSessions.idleTitle')"
      :description="t('staleAgentSessions.idleDescription')"
    >
      <Button size="lg" type="button" :disabled="store.busy" @click="store.scan()">
        <MdIcon :name="ICON_NAMES.search" :size="17" />
        {{ t('staleAgentSessions.scan') }}
      </Button>
    </MdEmptyState>

    <MdEmptyState
      v-else-if="!store.result.supported"
      :icon-name="ICON_NAMES.process"
      :title="t('staleAgentSessions.unsupportedTitle')"
      :description="t('staleAgentSessions.unsupportedDescription')"
    />

    <MdEmptyState
      v-else-if="!sessions.length"
      :icon-name="ICON_NAMES.process"
      :title="t('staleAgentSessions.emptyTitle')"
      :description="t('staleAgentSessions.emptyDescription')"
    />

    <template v-else>
      <div class="pb-2 text-sm text-muted-foreground" :aria-busy="store.scanning">
        {{
          t('staleAgentSessions.summary', {
            sessions: FormatService.integer(totals.sessions),
            processes: FormatService.integer(totals.processes),
            memory: totals.memory,
          })
        }}
      </div>
      <MdInlineNotice class="mb-3" tone="info">{{ t('staleAgentSessions.criteriaNotice') }}</MdInlineNotice>
      <ul class="m-0 flex list-none flex-col gap-1.5 p-0">
        <MdStaleAgentSessionRow
          v-for="session in sessions"
          :key="`${session.rootPid}-${session.rootStartedAtMs}`"
          :session="session"
          :expanded="expanded.has(session.rootPid)"
          :busy="store.busy"
          @toggle="toggle(session.rootPid)"
          @terminate="pending = session"
        />
      </ul>
    </template>

    <MdConfirmDialog
      v-model:open="confirmOpen"
      :title="t('staleAgentSessions.confirmTitle')"
      :description="
        t('staleAgentSessions.confirmDescription', { count: FormatService.integer(pending?.processes.length ?? 0) })
      "
      :cancel-label="t('common.cancel')"
      :confirm-label="t('staleAgentSessions.terminate')"
      confirm-variant="destructive"
      @confirm="confirmTerminate"
    />
  </MdPageShell>
</template>
