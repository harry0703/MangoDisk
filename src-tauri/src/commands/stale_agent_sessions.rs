use mangodisk_core::system_resources::{
    stale_agent_sessions::{StaleAgentSessionService, StaleAgentSessionsResult},
    stale_agent_termination::SessionTerminationResult,
};

use super::error::{run_blocking, CommandResult};

#[tauri::command]
pub async fn scan_stale_agent_sessions() -> CommandResult<StaleAgentSessionsResult> {
    run_blocking("scan_stale_agent_sessions", StaleAgentSessionService::scan).await
}

#[tauri::command]
pub async fn terminate_stale_agent_session(
    root_pid: u32,
    root_started_at_ms: u64,
) -> CommandResult<SessionTerminationResult> {
    run_blocking("terminate_stale_agent_session", move || {
        StaleAgentSessionService::terminate(root_pid, root_started_at_ms)
    })
    .await
}
