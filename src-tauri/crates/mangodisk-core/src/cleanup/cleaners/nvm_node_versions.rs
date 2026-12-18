//! Superseded Node.js versions installed by nvm.
//!
//! The rule cannot be declarative because the default version is named by an
//! alias file, not by a path. Every installed version except the one that
//! `alias/default` resolves to is offered. The cleaner never runs `nvm` or
//! `node`, and any alias it cannot resolve makes the whole preview limited
//! instead of guessing which version is in use.

use std::{
    cmp::Reverse,
    fs,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    time::Instant,
};

use mangodisk_platform::{current_platform, Platform};

use crate::{
    cleanup::{
        source_selection::SourceScope, CleanupActionKind, CleanupActionReason, CleanupActionResult,
        CleanupActionStatus, CleanupCategory, CleanupGroup, CleanupSourceBlockReason,
        CleanupSourceDetail, RiskLevel, ScanItemStatus, ScanRuleResult,
    },
    filesystem::{
        metadata::{display_path, is_link_like},
        permanent_delete::{
            delete_directory_tree_permanently_with_cancellation, prepare_path_for_permanent_delete,
        },
    },
    shared::operation::OperationGuard,
};

pub(super) const CLEANER_ID: &str = "special.nvm-node-versions";
pub(super) const CLEANER_REVISION: &str = "nvm-node-versions-v1-default-alias-protected";

const MAX_PREVIEW_SOURCES: usize = 256;
// nvm aliases may chain (`default` -> `lts/*` -> `lts/iron` -> `v20.1.0`).
const MAX_ALIAS_DEPTH: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct NodeVersion([u64; 3]);

impl NodeVersion {
    fn parse(name: &str) -> Option<Self> {
        let digits = name.strip_prefix('v')?;
        let mut parts = digits.split('.');
        let version = Self([
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
        ]);
        parts.next().is_none().then_some(version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InstalledVersion {
    name: String,
    version: NodeVersion,
    path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VersionCandidate {
    installed: InstalledVersion,
    bytes: u64,
    file_count: u64,
    complete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiscoverError {
    Cancelled,
    /// The layout or the default alias cannot be trusted.
    Unresolved,
}

pub(super) fn preview(
    is_cancelled: &(dyn Fn() -> bool + Sync),
    report_path: &(dyn Fn(&Path) + Sync),
    report_files: &(dyn Fn(&Path, u64, u64) + Sync),
) -> ScanRuleResult {
    let started = Instant::now();
    let Some(root) = nvm_root() else {
        return unavailable_rule(ScanItemStatus::Limited, 0);
    };
    if !root.join("versions/node").is_dir() {
        return unavailable_rule(ScanItemStatus::NotApplicable, 0);
    }
    match discover_candidates(&root, is_cancelled, report_path, report_files) {
        Ok(candidates) => candidate_rule(candidates, started.elapsed().as_millis() as u64),
        Err(error) => {
            log::warn!("nvm_node_versions_preview_limited reason={error:?}");
            unavailable_rule(
                ScanItemStatus::Limited,
                started.elapsed().as_millis() as u64,
            )
        }
    }
}

pub(super) fn limited_rule() -> ScanRuleResult {
    unavailable_rule(ScanItemStatus::Limited, 0)
}

pub(super) fn execute(
    scope: Option<&SourceScope>,
    dry_run: bool,
    operation: &OperationGuard,
) -> CleanupActionResult {
    let Some(root) = nvm_root() else {
        return failed_action(0, CleanupActionReason::PreflightFailed);
    };
    let cancelled = || operation.cancelled().load(Ordering::Relaxed);
    let candidates = match discover_candidates(&root, &cancelled, &|_| {}, &|_, _, _| {}) {
        Ok(candidates) => candidates,
        Err(DiscoverError::Cancelled) => return failed_action(0, CleanupActionReason::Cancelled),
        Err(DiscoverError::Unresolved) => {
            return failed_action(0, CleanupActionReason::PreflightFailed)
        }
    };
    if let Some(scope) = scope {
        if scope
            .validate_known_paths(
                candidates
                    .iter()
                    .map(|candidate| candidate.installed.path.as_path()),
            )
            .is_err()
        {
            return failed_action(0, CleanupActionReason::PreflightFailed);
        }
    }
    let selected = candidates
        .into_iter()
        .filter(|candidate| candidate.complete)
        .filter(|candidate| scope.is_none_or(|scope| scope.selects(&candidate.installed.path)))
        .collect::<Vec<_>>();
    let expected_bytes = selected.iter().map(|candidate| candidate.bytes).sum();
    if dry_run {
        return completed_action(
            CleanupActionStatus::Previewed,
            false,
            expected_bytes,
            0,
            selected.len() as u64,
            0,
        );
    }

    let mut released_bytes = 0_u64;
    let mut affected_item_count = 0_u64;
    let mut failed_item_count = 0_u64;
    let mut was_cancelled = false;
    for candidate in selected {
        if operation.ensure_not_cancelled().is_err() {
            was_cancelled = true;
            break;
        }
        let prepared = match prepare_path_for_permanent_delete(&candidate.installed.path) {
            Ok(prepared) if prepared.metadata().is_dir() => prepared,
            _ => {
                failed_item_count += 1;
                continue;
            }
        };
        match delete_directory_tree_permanently_with_cancellation(prepared, 0, 0, &cancelled) {
            Ok(outcome) => {
                released_bytes = released_bytes.saturating_add(outcome.released_bytes());
                affected_item_count += 1;
            }
            Err(error) => {
                log::warn!(
                    "nvm_node_version_delete_failed path={} released_bytes={} error={}",
                    display_path(&candidate.installed.path),
                    error.released_bytes(),
                    mangodisk_platform::diagnostics::text(&error)
                );
                released_bytes = released_bytes.saturating_add(error.released_bytes());
                failed_item_count += 1;
            }
        }
    }
    let status = if was_cancelled && affected_item_count == 0 {
        CleanupActionStatus::Blocked
    } else if was_cancelled {
        CleanupActionStatus::Partial
    } else if failed_item_count == 0 {
        CleanupActionStatus::Completed
    } else if affected_item_count > 0 {
        CleanupActionStatus::Partial
    } else {
        CleanupActionStatus::Failed
    };
    log::info!(
        "nvm_node_versions_clean_finished expected_bytes={expected_bytes} released_bytes={released_bytes} affected_versions={affected_item_count} failed_versions={failed_item_count} cancelled={was_cancelled}"
    );
    completed_action(
        status,
        was_cancelled,
        expected_bytes,
        released_bytes,
        affected_item_count,
        failed_item_count,
    )
}

fn nvm_root() -> Option<PathBuf> {
    // The default nvm location only: a GUI process does not inherit NVM_DIR
    // from the user's shell profile.
    current_platform()
        .user_directories()
        .ok()
        .map(|directories| directories.home_directory().join(".nvm"))
}

fn discover_candidates(
    root: &Path,
    is_cancelled: &(dyn Fn() -> bool + Sync),
    report_path: &(dyn Fn(&Path) + Sync),
    report_files: &(dyn Fn(&Path, u64, u64) + Sync),
) -> Result<Vec<VersionCandidate>, DiscoverError> {
    let installed = list_installed(&root.join("versions/node"), is_cancelled)?;
    let protected = resolve_default(root, &installed)?;
    let mut candidates = Vec::new();
    for version in installed {
        if is_cancelled() {
            return Err(DiscoverError::Cancelled);
        }
        if version.name == protected {
            continue;
        }
        report_path(&version.path);
        let (bytes, file_count, complete) = measure_tree(&version.path, is_cancelled)?;
        report_files(&version.path, file_count, bytes);
        candidates.push(VersionCandidate {
            installed: version,
            bytes,
            file_count,
            complete,
        });
    }
    candidates.sort_by_key(|candidate| Reverse(candidate.bytes));
    Ok(candidates)
}

/// Sums regular files without following links. A Node.js install contains
/// internal links (`bin/npm`, `bin/npx`); they are removed as links by the tree
/// deletion and never followed, so they do not make a measurement incomplete.
/// Only unreadable entries do.
fn measure_tree(
    root: &Path,
    is_cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<(u64, u64, bool), DiscoverError> {
    let (mut bytes, mut files, mut complete) = (0_u64, 0_u64, true);
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        if is_cancelled() {
            return Err(DiscoverError::Cancelled);
        }
        let Ok(entries) = fs::read_dir(&directory) else {
            complete = false;
            continue;
        };
        for entry in entries {
            let Ok(entry) = entry else {
                complete = false;
                continue;
            };
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                complete = false;
                continue;
            };
            if is_link_like(&metadata) {
                continue;
            }
            if metadata.is_dir() {
                stack.push(entry.path());
            } else if metadata.is_file() {
                bytes = bytes.saturating_add(metadata.len());
                files += 1;
            }
        }
    }
    Ok((bytes, files, complete))
}

/// Lists direct `vX.Y.Z` directories. Links and unrecognised names are ignored
/// so a redirected version can never become a deletion target.
fn list_installed(
    versions: &Path,
    is_cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Vec<InstalledVersion>, DiscoverError> {
    let metadata = fs::symlink_metadata(versions).map_err(|_| DiscoverError::Unresolved)?;
    if is_link_like(&metadata) || !metadata.is_dir() {
        return Err(DiscoverError::Unresolved);
    }
    let mut installed = Vec::new();
    for entry in fs::read_dir(versions).map_err(|_| DiscoverError::Unresolved)? {
        if is_cancelled() {
            return Err(DiscoverError::Cancelled);
        }
        let entry = entry.map_err(|_| DiscoverError::Unresolved)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(version) = NodeVersion::parse(&name) else {
            continue;
        };
        let metadata = fs::symlink_metadata(entry.path()).map_err(|_| DiscoverError::Unresolved)?;
        if is_link_like(&metadata) || !metadata.is_dir() {
            continue;
        }
        installed.push(InstalledVersion {
            name,
            version,
            path: entry.path(),
        });
    }
    Ok(installed)
}

/// Returns the directory name that `alias/default` points to. A missing,
/// unreadable, cyclic, or unmatched alias is `Unresolved`: with no proof of the
/// default version, nothing is offered.
fn resolve_default(root: &Path, installed: &[InstalledVersion]) -> Result<String, DiscoverError> {
    let mut value = read_alias(root, "default").ok_or(DiscoverError::Unresolved)?;
    for _ in 0..MAX_ALIAS_DEPTH {
        if let Some(name) = match_installed(&value, installed) {
            return Ok(name);
        }
        value = read_alias(root, &value).ok_or(DiscoverError::Unresolved)?;
    }
    Err(DiscoverError::Unresolved)
}

fn match_installed(value: &str, installed: &[InstalledVersion]) -> Option<String> {
    let highest = |matches: &dyn Fn(&InstalledVersion) -> bool| {
        installed
            .iter()
            .filter(|version| matches(version))
            .max_by_key(|version| version.version)
            .map(|version| version.name.clone())
    };
    if matches!(value, "node" | "stable") {
        return highest(&|_| true);
    }
    let digits = value.strip_prefix('v').unwrap_or(value);
    let components = digits.split('.').collect::<Vec<_>>();
    let is_version = !digits.is_empty()
        && components.len() <= 3
        && components
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    if !is_version {
        return None;
    }
    // nvm resolves a partial version such as `22` to the newest installed 22.x.
    let wanted = components
        .iter()
        .map(|part| part.parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()?;
    highest(&|version| wanted.iter().zip(version.version.0).all(|(a, b)| *a == b))
}

fn read_alias(root: &Path, name: &str) -> Option<String> {
    // Alias names are plain tokens or `lts/<token>`; anything else could
    // address a file outside the alias directory.
    let valid = name.split('/').count() <= 2
        && name.split('/').enumerate().all(|(index, part)| {
            part == "*" && index == 1 && name.starts_with("lts/")
                || !part.is_empty()
                    && part != "."
                    && part != ".."
                    && part.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')
                    })
        });
    if !valid {
        return None;
    }
    let path = root.join("alias").join(name);
    let metadata = fs::symlink_metadata(&path).ok()?;
    if !metadata.is_file() || metadata.len() > 256 {
        return None;
    }
    let text = fs::read_to_string(path).ok()?;
    let value = text.lines().next()?.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn candidate_rule(candidates: Vec<VersionCandidate>, elapsed_ms: u64) -> ScanRuleResult {
    let bytes = candidates.iter().map(|candidate| candidate.bytes).sum();
    let file_count = candidates
        .iter()
        .map(|candidate| candidate.file_count)
        .sum();
    let source_count = candidates.len() as u64;
    let selectable = candidates.iter().any(|candidate| candidate.complete);
    let sources = candidates
        .iter()
        .take(MAX_PREVIEW_SOURCES)
        .map(|candidate| CleanupSourceDetail {
            path: display_path(&candidate.installed.path),
            bytes: candidate.bytes,
            file_count: candidate.file_count,
            modified_at_ms: None,
            block_reason: (!candidate.complete)
                .then_some(CleanupSourceBlockReason::IncompleteMeasurement),
            worktree: None,
        })
        .collect();
    ScanRuleResult {
        rule_id: CLEANER_ID.to_string(),
        category: CleanupCategory::Development,
        group: CleanupGroup::Development,
        risk: RiskLevel::Recoverable,
        default_selected: false,
        recommended_selected: false,
        bytes,
        file_count,
        available: true,
        selectable,
        status: if candidates.is_empty() {
            ScanItemStatus::Clean
        } else if selectable {
            ScanItemStatus::Found
        } else {
            ScanItemStatus::ReviewOnly
        },
        running_processes: Vec::new(),
        requires_app_close: false,
        sources,
        source_count,
        sources_truncated: source_count > MAX_PREVIEW_SOURCES as u64,
        scan_elapsed_ms: elapsed_ms,
    }
}

fn unavailable_rule(status: ScanItemStatus, elapsed_ms: u64) -> ScanRuleResult {
    ScanRuleResult {
        rule_id: CLEANER_ID.to_string(),
        category: CleanupCategory::Development,
        group: CleanupGroup::Development,
        risk: RiskLevel::Recoverable,
        default_selected: false,
        recommended_selected: false,
        bytes: 0,
        file_count: 0,
        available: status != ScanItemStatus::NotApplicable,
        selectable: false,
        status,
        running_processes: Vec::new(),
        requires_app_close: false,
        sources: Vec::new(),
        source_count: 0,
        sources_truncated: false,
        scan_elapsed_ms: elapsed_ms,
    }
}

fn failed_action(bytes_expected: u64, reason: CleanupActionReason) -> CleanupActionResult {
    CleanupActionResult {
        rule_id: CLEANER_ID.to_string(),
        action_kind: CleanupActionKind::Delete,
        status: if reason == CleanupActionReason::Cancelled {
            CleanupActionStatus::Blocked
        } else {
            CleanupActionStatus::Failed
        },
        reason_code: Some(reason),
        bytes_expected,
        released_bytes: 0,
        affected_item_count: 0,
        failed_item_count: u64::from(reason != CleanupActionReason::Cancelled),
        running_processes: Vec::new(),
    }
}

fn completed_action(
    status: CleanupActionStatus,
    was_cancelled: bool,
    bytes_expected: u64,
    released_bytes: u64,
    affected_item_count: u64,
    failed_item_count: u64,
) -> CleanupActionResult {
    CleanupActionResult {
        rule_id: CLEANER_ID.to_string(),
        action_kind: CleanupActionKind::Delete,
        status,
        reason_code: if was_cancelled {
            Some(CleanupActionReason::Cancelled)
        } else {
            (failed_item_count > 0).then_some(CleanupActionReason::ItemsSkipped)
        },
        bytes_expected,
        released_bytes,
        affected_item_count,
        failed_item_count,
        running_processes: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn nvm_fixture(label: &str, versions: &[&str], default: Option<&str>) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "mangodisk-nvm-{label}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        for version in versions {
            let bin = root.join("versions/node").join(version).join("bin");
            fs::create_dir_all(&bin).expect("version fixture should be created");
            fs::write(bin.join("node"), b"node").expect("node payload should be written");
        }
        fs::create_dir_all(root.join("alias/lts")).expect("alias fixture should be created");
        if let Some(default) = default {
            fs::write(root.join("alias/default"), format!("{default}\n"))
                .expect("default alias should be written");
        }
        root
    }

    fn offered(root: &Path) -> Result<Vec<String>, DiscoverError> {
        let mut names = discover_candidates(root, &|| false, &|_| {}, &|_, _, _| {})?
            .into_iter()
            .map(|candidate| candidate.installed.name)
            .collect::<Vec<_>>();
        names.sort();
        Ok(names)
    }

    #[test]
    fn partial_default_alias_protects_the_newest_matching_version() {
        let root = nvm_fixture(
            "partial",
            &["v20.18.1", "v22.13.1", "v22.23.5", "v24.21.0"],
            Some("22"),
        );
        assert_eq!(
            offered(&root).unwrap(),
            vec!["v20.18.1", "v22.13.1", "v24.21.0"]
        );
        fs::remove_dir_all(root).unwrap();
    }

    // nvm's `lts/*` alias file exists only on Unix; `*` is not a valid Windows file name.
    #[cfg(unix)]
    #[test]
    fn exact_and_chained_aliases_protect_one_version() {
        let root = nvm_fixture("chain", &["v18.0.0", "v20.1.0", "v20.9.0"], Some("lts/*"));
        fs::write(root.join("alias/lts/*"), "lts/iron\n").unwrap();
        fs::write(root.join("alias/lts/iron"), "v20.1.0\n").unwrap();
        assert_eq!(offered(&root).unwrap(), vec!["v18.0.0", "v20.9.0"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn node_alias_protects_the_highest_installed_version() {
        let root = nvm_fixture("node", &["v18.0.0", "v20.9.0"], Some("node"));
        assert_eq!(offered(&root).unwrap(), vec!["v18.0.0"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unresolvable_default_offers_nothing() {
        for default in [None, Some("system"), Some("../outside"), Some("99")] {
            let root = nvm_fixture("unresolved", &["v18.0.0", "v20.9.0"], default);
            assert_eq!(
                offered(&root),
                Err(DiscoverError::Unresolved),
                "{default:?}"
            );
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn alias_cycle_fails_closed() {
        let root = nvm_fixture("cycle", &["v18.0.0"], Some("a"));
        fs::write(root.join("alias/a"), "b").unwrap();
        fs::write(root.join("alias/b"), "a").unwrap();
        assert_eq!(offered(&root), Err(DiscoverError::Unresolved));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn internal_links_do_not_make_a_version_incomplete() {
        let root = nvm_fixture("internal-link", &["v18.0.0", "v20.9.0"], Some("20"));
        let bin = root.join("versions/node/v18.0.0/bin");
        std::os::unix::fs::symlink("node", bin.join("npm")).unwrap();
        let candidates = discover_candidates(&root, &|| false, &|_| {}, &|_, _, _| {}).unwrap();
        assert_eq!(candidates.len(), 1);
        assert!(candidates[0].complete);
        assert_eq!(candidates[0].bytes, 4);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn linked_and_unrecognised_entries_are_never_offered() {
        let root = nvm_fixture("links", &["v18.0.0", "v20.9.0"], Some("20"));
        let versions = root.join("versions/node");
        fs::create_dir_all(versions.join("not-a-version")).unwrap();
        std::os::unix::fs::symlink(root.join("alias"), versions.join("v16.0.0")).unwrap();
        assert_eq!(offered(&root).unwrap(), vec!["v18.0.0"]);
        fs::remove_dir_all(root).unwrap();
    }
}
