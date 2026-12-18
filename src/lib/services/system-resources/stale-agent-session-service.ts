import { invoke } from '@tauri-apps/api/core';

import type {
  SessionTerminationResult,
  StaleAgentSession,
  StaleAgentSessionsResult,
} from '@/lib/models/system-resources/stale-agent-sessions';

export class StaleAgentSessionService {
  static scan(): Promise<StaleAgentSessionsResult> {
    return invoke<StaleAgentSessionsResult>('scan_stale_agent_sessions');
  }

  /** Core detects the session again and refuses a root that is no longer stale. */
  static terminate(session: Pick<StaleAgentSession, 'rootPid' | 'rootStartedAtMs'>): Promise<SessionTerminationResult> {
    return invoke<SessionTerminationResult>('terminate_stale_agent_session', {
      rootPid: session.rootPid,
      rootStartedAtMs: session.rootStartedAtMs,
    });
  }
}
