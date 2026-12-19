//! Process facts for tree analysis and identity-verified signalling.
//!
//! The snapshot reports every visible process so ancestor chains stay complete,
//! but argument vectors and counters are read only for the current user's
//! processes. Signalling accepts a process only together with the start time that
//! was observed when it was selected, so a recycled PID is never signalled.
//! Only macOS is implemented; other platforms report an empty snapshot.
use std::path::PathBuf;

use crate::PlatformResult;

/// Whether this platform can enumerate and signal processes.
pub const SUPPORTED: bool = cfg!(target_os = "macos");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRecord {
    pub pid: u32,
    pub ppid: u32,
    /// Kernel start time in microseconds since the Unix epoch; with the PID it identifies one process.
    pub started_at_micros: u64,
    pub owned_by_current_user: bool,
    pub executable: Option<PathBuf>,
    pub name: String,
    /// Empty when the arguments are unreadable.
    pub args: Vec<String>,
    /// Cumulative user plus system CPU time; `None` when unreadable.
    pub cpu_time_ms: Option<u64>,
    pub resident_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProcessRef {
    pub pid: u32,
    pub started_at_micros: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSignal {
    Terminate,
    Kill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalOutcome {
    Delivered,
    NotRunning,
    /// The PID now belongs to another process; nothing was signalled.
    IdentityChanged,
    Refused,
    Failed,
    Unsupported,
}

#[cfg(target_os = "macos")]
pub fn snapshot() -> PlatformResult<Vec<ProcessRecord>> {
    crate::macos::process_tree::snapshot()
}

#[cfg(not(target_os = "macos"))]
pub fn snapshot() -> PlatformResult<Vec<ProcessRecord>> {
    Ok(Vec::new())
}

/// True while exactly this process instance is alive and not an unreaped zombie.
#[cfg(target_os = "macos")]
pub fn is_running(target: ProcessRef) -> bool {
    crate::macos::process_tree::is_running(target)
}

#[cfg(not(target_os = "macos"))]
pub fn is_running(_target: ProcessRef) -> bool {
    false
}

/// Signals the process only while it still has the recorded start time.
#[cfg(target_os = "macos")]
pub fn signal(target: ProcessRef, signal: ProcessSignal) -> SignalOutcome {
    crate::macos::process_tree::signal(target, signal)
}

#[cfg(not(target_os = "macos"))]
pub fn signal(_target: ProcessRef, _signal: ProcessSignal) -> SignalOutcome {
    SignalOutcome::Unsupported
}
