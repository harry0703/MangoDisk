import { defineStore } from 'pinia';

import { LOG_DOMAINS, LOG_EVENTS } from '@/lib/models/diagnostics/telemetry';
import type {
  SessionTerminationResult,
  StaleAgentSession,
  StaleAgentSessionsResult,
} from '@/lib/models/system-resources/stale-agent-sessions';
import { LoggerService } from '@/lib/services/diagnostics/logger-service';
import { StaleAgentSessionService } from '@/lib/services/system-resources/stale-agent-session-service';

import { useAppStore } from './app-store';

interface StaleAgentSessionsState {
  result: StaleAgentSessionsResult | null;
  scanning: boolean;
  /** Root PID of the session being terminated. */
  terminatingRootPid: number | null;
  /** Per-process outcome of the last termination, kept visible after the rescan. */
  termination: SessionTerminationResult | null;
}

export const useStaleAgentSessionsStore = defineStore('staleAgentSessions', {
  state: (): StaleAgentSessionsState => ({
    result: null,
    scanning: false,
    terminatingRootPid: null,
    termination: null,
  }),
  getters: {
    busy: state => state.scanning || state.terminatingRootPid !== null,
  },
  actions: {
    async scan() {
      if (this.scanning) return;
      this.scanning = true;
      try {
        this.result = await StaleAgentSessionService.scan();
      } catch (error) {
        LoggerService.warn(LOG_DOMAINS.staleAgentSessions, LOG_EVENTS.staleAgentSessionsScanFailed, { error });
        useAppStore().reportError(error);
      } finally {
        this.scanning = false;
      }
    },
    async terminate(session: StaleAgentSession) {
      if (this.busy) return;
      this.terminatingRootPid = session.rootPid;
      this.termination = null;
      try {
        this.termination = await StaleAgentSessionService.terminate(session);
      } catch (error) {
        LoggerService.warn(LOG_DOMAINS.staleAgentSessions, LOG_EVENTS.staleAgentSessionTerminateFailed, {
          rootPid: session.rootPid,
          error,
        });
        useAppStore().reportError(error);
      } finally {
        this.terminatingRootPid = null;
      }
      // The live process table, not the termination report, decides what is still listed.
      await this.scan();
    },
  },
});
