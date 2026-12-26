export type AgentRootKind = 'claude' | 'codex' | 'gemini' | 'aider' | 'opencode' | 'cursorAgent' | 'mcpServer';

export interface StaleAgentProcess {
  pid: number;
  parentPid: number;
  name: string;
  command: string;
  residentBytes: number;
  /** Distance from the session root; the root is 0. */
  depth: number;
}

export interface StaleAgentSession {
  rootPid: number;
  /** With the PID, names this exact session for termination. */
  rootStartedAtMs: number;
  kind: AgentRootKind;
  command: string;
  ageSeconds: number;
  childCount: number;
  residentBytes: number;
  processes: StaleAgentProcess[];
}

export interface StaleAgentSessionsResult {
  schemaVersion: number;
  /** False on platforms without a process-tree implementation. */
  supported: boolean;
  sessions: StaleAgentSession[];
  elapsedMs: number;
}

export type ProcessTerminationOutcome =
  'terminated' | 'killed' | 'alreadyExited' | 'identityChanged' | 'failed' | 'stillRunning';

export interface ProcessTerminationResult {
  pid: number;
  name: string;
  outcome: ProcessTerminationOutcome;
}

export interface SessionTerminationResult {
  schemaVersion: number;
  operationId: string;
  rootPid: number;
  status: 'completed' | 'partial';
  processes: ProcessTerminationResult[];
  elapsedMs: number;
}
