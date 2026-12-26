use std::{cell::RefCell, collections::HashMap};

use super::*;

#[derive(Clone, Copy)]
struct Behavior {
    started_at_micros: u64,
    running: bool,
    ignores_terminate: bool,
    unkillable: bool,
    refuses_signals: bool,
}

#[derive(Default)]
struct FakeControl {
    table: RefCell<HashMap<u32, Behavior>>,
    signals: RefCell<Vec<(u32, ProcessSignal)>>,
}

impl FakeControl {
    fn with(processes: &[(u32, u64)]) -> Self {
        let control = Self::default();
        for (pid, started_at_micros) in processes {
            control.table.borrow_mut().insert(
                *pid,
                Behavior {
                    started_at_micros: *started_at_micros,
                    running: true,
                    ignores_terminate: false,
                    unkillable: false,
                    refuses_signals: false,
                },
            );
        }
        control
    }

    fn adjust(&self, pid: u32, change: impl FnOnce(&mut Behavior)) {
        change(self.table.borrow_mut().get_mut(&pid).unwrap());
    }
}

impl ProcessControl for FakeControl {
    /// Mirrors the platform guard: a different start time is never signalled.
    fn signal(&self, target: ProcessRef, signal: ProcessSignal) -> SignalOutcome {
        let mut table = self.table.borrow_mut();
        let Some(live) = table.get_mut(&target.pid).filter(|live| live.running) else {
            return SignalOutcome::NotRunning;
        };
        if live.started_at_micros != target.started_at_micros {
            return SignalOutcome::IdentityChanged;
        }
        if live.refuses_signals {
            return SignalOutcome::Refused;
        }
        self.signals.borrow_mut().push((target.pid, signal));
        match signal {
            ProcessSignal::Terminate if live.ignores_terminate => {}
            ProcessSignal::Kill if live.unkillable => {}
            _ => live.running = false,
        }
        SignalOutcome::Delivered
    }

    fn is_running(&self, target: ProcessRef) -> bool {
        self.table
            .borrow()
            .get(&target.pid)
            .is_some_and(|live| live.running && live.started_at_micros == target.started_at_micros)
    }
}

fn target(pid: u32) -> ProcessRef {
    ProcessRef {
        pid,
        started_at_micros: 1_000 + u64::from(pid),
    }
}

const FAST: Timings = Timings {
    grace: Duration::from_millis(20),
    kill_wait: Duration::from_millis(20),
    poll: Duration::from_millis(1),
};

fn outcome_of(
    results: &[(ProcessRef, ProcessTerminationOutcome)],
    pid: u32,
) -> ProcessTerminationOutcome {
    results
        .iter()
        .find(|(target, _)| target.pid == pid)
        .unwrap()
        .1
}

#[test]
fn children_receive_sigterm_before_their_parents() {
    let control = FakeControl::with(&[(10, 1_010), (11, 1_011), (12, 1_012)]);

    let results = terminate_in_order(&control, &[target(12), target(11), target(10)], &FAST);

    assert_eq!(
        *control.signals.borrow(),
        [
            (12, ProcessSignal::Terminate),
            (11, ProcessSignal::Terminate),
            (10, ProcessSignal::Terminate)
        ]
    );
    assert!(results
        .iter()
        .all(|(_, outcome)| *outcome == ProcessTerminationOutcome::Terminated));
}

#[test]
fn survivors_of_sigterm_are_killed_and_cooperative_processes_are_not() {
    let control = FakeControl::with(&[(10, 1_010), (11, 1_011)]);
    control.adjust(11, |live| live.ignores_terminate = true);

    let results = terminate_in_order(&control, &[target(11), target(10)], &FAST);

    assert_eq!(
        outcome_of(&results, 10),
        ProcessTerminationOutcome::Terminated
    );
    assert_eq!(outcome_of(&results, 11), ProcessTerminationOutcome::Killed);
    assert_eq!(
        control
            .signals
            .borrow()
            .iter()
            .filter(|(pid, signal)| *pid == 10 && *signal == ProcessSignal::Kill)
            .count(),
        0
    );
}

#[test]
fn a_process_that_survives_sigkill_is_reported_as_still_running() {
    let control = FakeControl::with(&[(10, 1_010)]);
    control.adjust(10, |live| {
        live.ignores_terminate = true;
        live.unkillable = true;
    });

    let results = terminate_in_order(&control, &[target(10)], &FAST);

    assert_eq!(
        outcome_of(&results, 10),
        ProcessTerminationOutcome::StillRunning
    );
}

#[test]
fn a_pid_whose_start_time_changed_is_never_signalled() {
    let control = FakeControl::with(&[(10, 1_010), (11, 1_011)]);
    // The PID was recycled after detection: the live process started later.
    control.adjust(11, |live| live.started_at_micros += 5);

    let results = terminate_in_order(&control, &[target(11), target(10)], &FAST);

    assert_eq!(
        outcome_of(&results, 11),
        ProcessTerminationOutcome::IdentityChanged
    );
    assert!(control.signals.borrow().iter().all(|(pid, _)| *pid != 11));
    assert!(
        control.table.borrow()[&11].running,
        "the unrelated process is untouched"
    );
    assert_eq!(
        outcome_of(&results, 10),
        ProcessTerminationOutcome::Terminated
    );
}

#[test]
fn a_process_that_is_already_gone_is_reported_without_a_signal() {
    let control = FakeControl::with(&[(10, 1_010)]);
    control.adjust(10, |live| live.running = false);

    let results = terminate_in_order(&control, &[target(10)], &FAST);

    assert_eq!(
        outcome_of(&results, 10),
        ProcessTerminationOutcome::AlreadyExited
    );
    assert!(control.signals.borrow().is_empty());
}

#[test]
fn refused_signals_are_failures() {
    let control = FakeControl::with(&[(10, 1_010)]);
    control.adjust(10, |live| live.refuses_signals = true);

    let results = terminate_in_order(&control, &[target(10)], &FAST);

    assert_eq!(outcome_of(&results, 10), ProcessTerminationOutcome::Failed);
}
