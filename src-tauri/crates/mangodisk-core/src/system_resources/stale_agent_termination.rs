//! Leaves-first termination of one detected agent session.
//!
//! Every signal goes through the platform identity guard, which compares the
//! kernel start time recorded at detection with the live process. A PID that was
//! recycled in the meantime is reported as `IdentityChanged` and never signalled.
use std::time::{Duration, Instant};

use mangodisk_platform::process_tree::{self, ProcessRef, ProcessSignal, SignalOutcome};
use serde::Serialize;

use super::stale_agent_sessions::DetectedSession;

/// Time given to SIGTERM before survivors are killed.
const TERMINATE_GRACE: Duration = Duration::from_secs(3);
/// Time given to SIGKILL before a process is reported as still running.
const KILL_WAIT: Duration = Duration::from_secs(1);
const POLL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProcessTerminationOutcome {
    /// Exited after SIGTERM.
    Terminated,
    /// Needed SIGKILL.
    Killed,
    /// Was gone before any signal was sent.
    AlreadyExited,
    /// The PID belongs to a different process now, so nothing was signalled.
    IdentityChanged,
    /// The signal was refused or failed.
    Failed,
    /// Still running after SIGKILL.
    StillRunning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SessionTerminationStatus {
    Completed,
    Partial,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessTerminationResult {
    pub pid: u32,
    pub name: String,
    pub outcome: ProcessTerminationOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTerminationResult {
    pub schema_version: u32,
    pub operation_id: String,
    pub root_pid: u32,
    pub status: SessionTerminationStatus,
    /// In signalling order: deepest processes first.
    pub processes: Vec<ProcessTerminationResult>,
    pub elapsed_ms: u64,
}

pub(crate) struct Timings {
    pub(crate) grace: Duration,
    pub(crate) kill_wait: Duration,
    pub(crate) poll: Duration,
}

/// Process operations behind the termination flow, replaceable in tests.
pub(crate) trait ProcessControl {
    fn signal(&self, target: ProcessRef, signal: ProcessSignal) -> SignalOutcome;
    fn is_running(&self, target: ProcessRef) -> bool;
}

struct PlatformControl;

impl ProcessControl for PlatformControl {
    fn signal(&self, target: ProcessRef, signal: ProcessSignal) -> SignalOutcome {
        process_tree::signal(target, signal)
    }

    fn is_running(&self, target: ProcessRef) -> bool {
        process_tree::is_running(target)
    }
}

pub(crate) fn terminate(detected: &DetectedSession) -> SessionTerminationResult {
    let started = Instant::now();
    let operation_id = uuid::Uuid::new_v4().to_string();
    let session = &detected.session;
    log::info!(
        "stale_agent_session_terminate_started operation_id={operation_id} root_pid={} process_count={}",
        session.root_pid,
        detected.leaves_first.len()
    );
    let outcomes = terminate_in_order(
        &PlatformControl,
        &detected.leaves_first,
        &Timings {
            grace: TERMINATE_GRACE,
            kill_wait: KILL_WAIT,
            poll: POLL_INTERVAL,
        },
    );
    let processes = outcomes
        .into_iter()
        .map(|(target, outcome)| {
            let name = session
                .processes
                .iter()
                .find(|process| process.pid == target.pid)
                .map(|process| process.name.clone())
                .unwrap_or_default();
            log::info!(
                "stale_agent_process_terminated operation_id={operation_id} pid={} name={} outcome={outcome:?}",
                target.pid,
                mangodisk_platform::diagnostics::text(&name)
            );
            ProcessTerminationResult {
                pid: target.pid,
                name,
                outcome,
            }
        })
        .collect::<Vec<_>>();
    let status = if processes.iter().any(|process| {
        matches!(
            process.outcome,
            ProcessTerminationOutcome::Failed | ProcessTerminationOutcome::StillRunning
        )
    }) {
        SessionTerminationStatus::Partial
    } else {
        SessionTerminationStatus::Completed
    };
    let elapsed_ms = started.elapsed().as_millis() as u64;
    log::info!(
        "stale_agent_session_terminate_finished operation_id={operation_id} root_pid={} status={status:?} elapsed_ms={elapsed_ms}",
        session.root_pid
    );
    SessionTerminationResult {
        schema_version: 1,
        operation_id,
        root_pid: session.root_pid,
        status,
        processes,
        elapsed_ms,
    }
}

/// SIGTERM in the given order, a bounded wait, then SIGKILL for survivors in the same order.
pub(crate) fn terminate_in_order(
    control: &impl ProcessControl,
    targets: &[ProcessRef],
    timings: &Timings,
) -> Vec<(ProcessRef, ProcessTerminationOutcome)> {
    let mut outcomes = targets
        .iter()
        .map(|target| (*target, None::<ProcessTerminationOutcome>))
        .collect::<Vec<_>>();

    let mut delivered = Vec::new();
    for (index, target) in targets.iter().enumerate() {
        match control.signal(*target, ProcessSignal::Terminate) {
            SignalOutcome::Delivered => delivered.push(index),
            other => outcomes[index].1 = Some(unsignalled_outcome(other)),
        }
    }
    let mut survivors = delivered.clone();
    wait_until_stopped(
        control,
        targets,
        &mut survivors,
        timings.grace,
        timings.poll,
    );
    for index in delivered {
        if !survivors.contains(&index) {
            outcomes[index].1 = Some(ProcessTerminationOutcome::Terminated);
        }
    }

    let mut killed = Vec::new();
    for index in survivors {
        match control.signal(targets[index], ProcessSignal::Kill) {
            SignalOutcome::Delivered => killed.push(index),
            // Exited between the wait and the kill.
            SignalOutcome::NotRunning => {
                outcomes[index].1 = Some(ProcessTerminationOutcome::Terminated)
            }
            other => outcomes[index].1 = Some(unsignalled_outcome(other)),
        }
    }
    let mut remaining = killed.clone();
    wait_until_stopped(
        control,
        targets,
        &mut remaining,
        timings.kill_wait,
        timings.poll,
    );
    for index in killed {
        outcomes[index].1 = Some(if remaining.contains(&index) {
            ProcessTerminationOutcome::StillRunning
        } else {
            ProcessTerminationOutcome::Killed
        });
    }
    outcomes
        .into_iter()
        .map(|(target, outcome)| (target, outcome.unwrap_or(ProcessTerminationOutcome::Failed)))
        .collect()
}

fn unsignalled_outcome(outcome: SignalOutcome) -> ProcessTerminationOutcome {
    match outcome {
        SignalOutcome::NotRunning => ProcessTerminationOutcome::AlreadyExited,
        SignalOutcome::IdentityChanged => ProcessTerminationOutcome::IdentityChanged,
        _ => ProcessTerminationOutcome::Failed,
    }
}

/// Drops indices from `pending` once their process has stopped, until the deadline.
fn wait_until_stopped(
    control: &impl ProcessControl,
    targets: &[ProcessRef],
    pending: &mut Vec<usize>,
    timeout: Duration,
    poll: Duration,
) {
    let deadline = Instant::now() + timeout;
    loop {
        pending.retain(|index| control.is_running(targets[*index]));
        if pending.is_empty() || Instant::now() >= deadline {
            return;
        }
        std::thread::sleep(poll);
    }
}

#[cfg(test)]
#[path = "stale_agent_termination_tests.rs"]
mod tests;
