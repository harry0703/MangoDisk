//! Time Machine local APFS snapshots: parsing, age rule and the administrator command.
//!
//! Only `com.apple.TimeMachine.<date>.local` snapshots older than 24 hours are ever candidates.
//! System update snapshots (`com.apple.os.update-*`) never match. Core (read-only preview) and
//! the system-maintenance task (privileged deletion) share this single implementation.

use std::{collections::HashSet, path::Path, time::Duration};

use chrono::{DateTime, Duration as ChronoDuration, Local, NaiveDateTime, TimeZone};

use crate::{
    run_controlled_command, ControlledCommandError, ControlledCommandLimits,
    ControlledEnvironmentPolicy, ControlledExecutable, PlatformError, PlatformErrorCode,
    PlatformResult,
};

/// Absolute path: the privileged command must never depend on `PATH`.
pub(super) const TMUTIL_PATH: &str = "/usr/bin/tmutil";
const SNAPSHOT_PREFIX: &str = "com.apple.TimeMachine.";
const SNAPSHOT_SUFFIX: &str = ".local";
const DATE_FORMAT: &str = "%Y-%m-%d-%H%M%S";
const MINIMUM_AGE_HOURS: i64 = 24;
const LIST_LIMITS: ControlledCommandLimits = ControlledCommandLimits {
    timeout: Duration::from_secs(15),
    stdout_bytes: 256 * 1024,
    stderr_bytes: 64 * 1024,
};

/// Snapshot inventory of the root volume at one instant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacosLocalSnapshots {
    /// Number of Time Machine local snapshots, including ones that are too recent to remove.
    pub total: usize,
    /// Validated dates (`YYYY-MM-DD-HHMMSS`) older than 24 hours, oldest first.
    pub eligible: Vec<String>,
}

/// Lists Time Machine local snapshots of `/` without administrator rights.
pub fn macos_local_snapshots(
    is_cancelled: &(dyn Fn() -> bool + Sync),
) -> PlatformResult<MacosLocalSnapshots> {
    let executable = ControlledExecutable::capture(Path::new(TMUTIL_PATH))
        .map_err(|_| PlatformError::new(PlatformErrorCode::Unsupported, "tmutil is unavailable"))?;
    let output = run_controlled_command(
        "macos_time_machine_list_local_snapshots",
        &executable,
        &["listlocalsnapshots", "/"],
        ControlledEnvironmentPolicy::Isolated,
        LIST_LIMITS,
        is_cancelled,
    )
    .map_err(|error| match error {
        ControlledCommandError::Cancelled => PlatformError::new(
            PlatformErrorCode::UserCancelled,
            "local snapshot listing was cancelled",
        ),
        _ => PlatformError::operation_failed("local snapshot listing failed"),
    })?;
    if !output.status.success() {
        return Err(PlatformError::operation_failed(
            "local snapshot listing failed",
        ));
    }
    let all = parse_snapshots(&String::from_utf8_lossy(&output.stdout));
    Ok(MacosLocalSnapshots {
        total: all.len(),
        eligible: eligible_snapshots(&all, Local::now()),
    })
}

/// Strict `YYYY-MM-DD-HHMMSS` check: the only shape allowed into a command.
pub(super) fn is_valid_snapshot_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 17
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 | 10 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
        && NaiveDateTime::parse_from_str(value, DATE_FORMAT).is_ok()
}

/// Extracts snapshot dates from `tmutil listlocalsnapshots /` output. Headers, non Time Machine
/// snapshots and malformed names are ignored. Order is preserved and duplicates are dropped.
pub(super) fn parse_snapshots(output: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    output
        .lines()
        .filter_map(|line| {
            let date = line
                .trim()
                .strip_prefix(SNAPSHOT_PREFIX)?
                .strip_suffix(SNAPSHOT_SUFFIX)?;
            is_valid_snapshot_date(date).then(|| date.to_string())
        })
        .filter(|date| seen.insert(date.clone()))
        .collect()
}

/// A snapshot qualifies only when it is strictly older than 24 hours in local time. Future,
/// nonexistent and unparsable timestamps fail closed.
pub(super) fn is_older_than_minimum_age(date: &str, now: DateTime<Local>) -> bool {
    let Ok(naive) = NaiveDateTime::parse_from_str(date, DATE_FORMAT) else {
        return false;
    };
    // `latest` picks the more recent reading of an ambiguous local time, i.e. the safer one.
    let Some(created) = Local.from_local_datetime(&naive).latest() else {
        return false;
    };
    now.signed_duration_since(created) > ChronoDuration::hours(MINIMUM_AGE_HOURS)
}

pub(super) fn eligible_snapshots(all: &[String], now: DateTime<Local>) -> Vec<String> {
    all.iter()
        .filter(|date| is_older_than_minimum_age(date, now))
        .cloned()
        .collect()
}

/// Dates from `targets` that are still present in a fresh listing.
pub(super) fn remaining_snapshots(targets: &[String], listing_after: &[String]) -> Vec<String> {
    let present = listing_after.iter().collect::<HashSet<_>>();
    targets
        .iter()
        .filter(|date| present.contains(date))
        .cloned()
        .collect()
}

/// Builds the shell command run as administrator. Every date is re-validated here, so a name that
/// does not match the strict shape is dropped rather than quoted. Dates contain only digits and
/// hyphens, so no shell quoting is needed. Commands are joined with `;` so one failing snapshot
/// does not block the rest; the caller verifies the outcome with a fresh listing because the
/// shell reports only the last exit status. Returns `None` when nothing valid remains.
pub(super) fn administrator_delete_command(dates: &[String]) -> Option<String> {
    let commands = dates
        .iter()
        .filter(|date| is_valid_snapshot_date(date))
        .map(|date| format!("{TMUTIL_PATH} deletelocalsnapshots {date}"))
        .collect::<Vec<_>>();
    (!commands.is_empty()).then(|| commands.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = "Snapshots for disk /:\n\
com.apple.TimeMachine.2026-04-24-215016.local\n\
com.apple.os.update-5203530F8BB20B9DABC5CE76A0FFE87CCC885EE69B8A5488C24B458A7555E3AB\n\
  com.apple.TimeMachine.2026-11-24-145655.local  \n\
com.apple.TimeMachine.2026-11-24-145655.local\n\
com.apple.TimeMachine.garbage.local\n\
com.apple.TimeMachine.2026-13-45-999999.local\n\
com.apple.TimeMachine.2026-04-24-215016\n\
\n\
not a snapshot at all\n";

    fn local(year: i32, month: u32, day: u32, hour: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(year, month, day, hour, 0, 0)
            .earliest()
            .expect("test instants avoid DST transitions")
    }

    #[test]
    fn listing_keeps_only_unique_valid_time_machine_snapshots() {
        assert_eq!(
            parse_snapshots(LISTING),
            vec!["2026-04-24-215016", "2026-11-24-145655"]
        );
        assert!(parse_snapshots("").is_empty());
        assert!(parse_snapshots("Snapshots for disk /:\n").is_empty());
    }

    #[test]
    fn system_update_snapshots_are_never_candidates() {
        let listing = "com.apple.os.update-ABCDEF\ncom.apple.os.update-MSUPrepareUpdate\n";
        assert!(parse_snapshots(listing).is_empty());
    }

    #[test]
    fn date_validation_rejects_injection_and_malformed_values() {
        assert!(is_valid_snapshot_date("2026-04-24-215016"));
        for bad in [
            "2026-04-24-215016; rm -rf /",
            "2026-04-24-215016\n",
            "$(reboot)",
            "2026-04-24-21501",
            "2026-04-24-2150160",
            "2026/04/24-215016",
            "2026-13-24-215016",
            "2026-04-31-215016",
            "2026-04-24-256161",
            "２０２６-04-24-215016",
            "",
            "--help",
        ] {
            assert!(!is_valid_snapshot_date(bad), "{bad:?} must be rejected");
        }
    }

    #[test]
    fn injection_like_listing_lines_are_dropped() {
        let listing = "com.apple.TimeMachine.2026-04-24-215016; rm -rf /.local\n\
com.apple.TimeMachine.$(reboot).local\n\
com.apple.TimeMachine.2026-04-24-215016 && id.local\n";
        assert!(parse_snapshots(listing).is_empty());
    }

    #[test]
    fn only_snapshots_older_than_24_hours_are_eligible() {
        let now = local(2026, 7, 15, 12);
        let all = vec![
            "2026-07-14-115959".to_string(), // 24 h 0 m 1 s
            "2026-07-14-120000".to_string(), // exactly 24 h: kept
            "2026-07-15-110000".to_string(), // 1 h
            "2026-07-16-120000".to_string(), // future: kept
            "2026-04-24-215016".to_string(),
        ];
        assert_eq!(
            eligible_snapshots(&all, now),
            vec!["2026-07-14-115959", "2026-04-24-215016"]
        );
    }

    #[test]
    fn unparsable_dates_are_not_eligible() {
        assert!(!is_older_than_minimum_age(
            "garbage",
            local(2026, 7, 15, 12)
        ));
    }

    #[test]
    fn remaining_snapshots_come_from_the_fresh_listing() {
        let targets = vec![
            "2026-04-24-215016".to_string(),
            "2026-05-01-010101".to_string(),
        ];
        let after = vec![
            "2026-05-01-010101".to_string(),
            "2026-11-24-145655".to_string(),
        ];
        assert_eq!(
            remaining_snapshots(&targets, &after),
            vec!["2026-05-01-010101"]
        );
        assert!(remaining_snapshots(&targets, &[]).is_empty());
        assert_eq!(remaining_snapshots(&targets, &targets), targets);
    }

    #[test]
    fn administrator_command_uses_absolute_tmutil_and_only_validated_dates() {
        let dates = vec![
            "2026-04-24-215016".to_string(),
            "2026-04-24-215016; rm -rf /".to_string(),
            "$(reboot)".to_string(),
            "2026-05-01-010101\nid".to_string(),
            "2026-05-01-010101".to_string(),
        ];
        assert_eq!(
            administrator_delete_command(&dates).as_deref(),
            Some(
                "/usr/bin/tmutil deletelocalsnapshots 2026-04-24-215016; \
/usr/bin/tmutil deletelocalsnapshots 2026-05-01-010101"
            )
        );
        assert_eq!(
            administrator_delete_command(&["1; reboot".to_string()]),
            None
        );
        assert_eq!(administrator_delete_command(&[]), None);
    }

    #[test]
    #[ignore = "reads the host snapshot list; never deletes"]
    fn host_listing_is_readable() {
        let snapshots = macos_local_snapshots(&|| false).expect("tmutil listing");
        println!("{snapshots:?}");
        assert!(snapshots.eligible.len() <= snapshots.total);
    }
}
