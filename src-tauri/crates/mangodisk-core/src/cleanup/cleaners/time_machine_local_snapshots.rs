//! Review-only Deep Cleanup row for stale Time Machine local snapshots.
//!
//! macOS normally thins these snapshots within a day; an old one is stuck and can pin hundreds of
//! gigabytes that no file deletion releases. Removing a snapshot needs administrator rights, so the
//! deletion lives in the macOS System Maintenance task
//! `macos.maintenance.time-machine-snapshots` (the project's existing administrator path). This row
//! only reports the finding and is never selectable. Parsing and the 24-hour rule are shared with
//! that task through `mangodisk_platform::macos_local_snapshots`.

use std::time::Instant;

use mangodisk_platform::{macos_local_snapshots, macos_volume_purgeable_bytes};

use crate::cleanup::{
    CleanupActionKind, CleanupActionReason, CleanupActionResult, CleanupActionStatus,
    CleanupCategory, CleanupGroup, RiskLevel, ScanItemStatus, ScanRuleResult,
};

pub(super) const CLEANER_ID: &str = "special.time-machine-local-snapshots";
pub(super) const CLEANER_REVISION: &str = "time-machine-local-snapshots-v2-review-only";

pub(super) fn preview(is_cancelled: &(dyn Fn() -> bool + Sync)) -> ScanRuleResult {
    let started = Instant::now();
    let rule = match macos_local_snapshots(is_cancelled) {
        Ok(snapshots) => {
            log::info!(
                "time_machine_snapshot_preview total={} eligible={} kept={}",
                snapshots.total,
                snapshots.eligible.len(),
                snapshots.total - snapshots.eligible.len()
            );
            if snapshots.eligible.is_empty() {
                rule(ScanItemStatus::Clean, 0, 0)
            } else {
                // Purgeable space is an estimate for the whole volume; unknown stays zero.
                let estimate = macos_volume_purgeable_bytes(std::path::Path::new("/"));
                rule(
                    ScanItemStatus::ReviewOnly,
                    estimate.unwrap_or(0),
                    snapshots.eligible.len() as u64,
                )
            }
        }
        Err(error) => {
            log::warn!("time_machine_snapshot_preview_limited reason={error:?}");
            rule(ScanItemStatus::Limited, 0, 0)
        }
    };
    ScanRuleResult {
        scan_elapsed_ms: started.elapsed().as_millis() as u64,
        ..rule
    }
}

pub(super) fn limited_rule() -> ScanRuleResult {
    rule(ScanItemStatus::Limited, 0, 0)
}

/// The row is never selectable, so a request for it is a registry violation: fail closed.
pub(super) fn execute() -> CleanupActionResult {
    CleanupActionResult {
        rule_id: CLEANER_ID.to_string(),
        action_kind: CleanupActionKind::Command,
        status: CleanupActionStatus::Blocked,
        reason_code: Some(CleanupActionReason::CleanerUnavailable),
        bytes_expected: 0,
        released_bytes: 0,
        affected_item_count: 0,
        failed_item_count: 1,
        running_processes: Vec::new(),
    }
}

fn rule(status: ScanItemStatus, bytes: u64, file_count: u64) -> ScanRuleResult {
    ScanRuleResult {
        rule_id: CLEANER_ID.to_string(),
        category: CleanupCategory::System,
        group: CleanupGroup::from(CleanupCategory::System),
        risk: RiskLevel::Recoverable,
        default_selected: false,
        recommended_selected: false,
        bytes,
        file_count,
        available: true,
        selectable: false,
        status,
        running_processes: Vec::new(),
        requires_app_close: false,
        sources: Vec::new(),
        source_count: 0,
        sources_truncated: false,
        scan_elapsed_ms: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_is_never_selectable() {
        for status in [
            ScanItemStatus::Clean,
            ScanItemStatus::ReviewOnly,
            ScanItemStatus::Limited,
        ] {
            let rule = rule(status, 10, 1);
            assert!(!rule.selectable && !rule.default_selected && !rule.recommended_selected);
        }
        assert_eq!(limited_rule().status, ScanItemStatus::Limited);
    }

    #[test]
    fn execution_request_is_blocked() {
        let action = execute();
        assert_eq!(action.status, CleanupActionStatus::Blocked);
        assert_eq!(action.released_bytes, 0);
    }
}
