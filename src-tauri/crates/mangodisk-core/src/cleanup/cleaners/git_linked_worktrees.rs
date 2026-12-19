//! Deep Cleanup row for linked Git worktrees whose work is already on a remote.
//!
//! Tools such as Claude Code, Codex, and `git worktree add` leave one full checkout per task.
//! Git owns the worktree registry, so this cleaner only asks Git: it lists the worktrees of each
//! known repository, classifies every linked one, and removes a worktree only through
//! `git worktree remove` (never `--force`, never a direct directory deletion). Entries whose
//! directory is already gone are removed with `git worktree prune`, which touches metadata only.
//!
//! Only two states are ever selectable: `Merged` (clean, unlocked, HEAD contained in a
//! remote-tracking branch, no commits ahead of the upstream) and `Stale`. Everything else is shown
//! as a review-only row with its reason. Squash-merged branches are not recognized as merged; that
//! is deliberately conservative.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use mangodisk_platform::{
    current_platform, run_controlled_command, ControlledCommandError, ControlledCommandLimits,
    ControlledCommandOutput, ControlledEnvironmentPolicy, ControlledExecutable, Platform,
};

use crate::{
    cleanup::{
        codex_worktrees, measurement::measure_path_filtered, source_selection::SourceScope,
        CleanupActionKind, CleanupActionReason, CleanupActionResult, CleanupActionStatus,
        CleanupCategory, CleanupGroup, CleanupSourceBlockReason, CleanupSourceDetail,
        CleanupWorktreeDetail, CleanupWorktreeState, RiskLevel, ScanItemStatus, ScanRuleResult,
    },
    filesystem::metadata::{display_path, is_link_like},
    shared::operation::OperationGuard,
    system_inventory::SystemInventorySnapshot,
};

use super::project_root_index;

pub(super) const CLEANER_ID: &str = "special.git-linked-worktrees";
pub(super) const CLEANER_REVISION: &str = "git-linked-worktrees-v1-remote-contained-clean";

const EXECUTABLE_ALIASES: &[&str] = &["git", "git.exe"];
const MAX_REPOSITORIES: usize = 128;
const MAX_WORKTREES_PER_REPOSITORY: usize = 512;
const MAX_PREVIEW_SOURCES: usize = 512;
// A project root may be a package inside a monorepo; look this many parents up for `.git`.
const MAX_REPOSITORY_ANCESTORS: usize = 8;
const DISCOVERY_BUDGET: Duration = Duration::from_secs(120);
const QUERY_TIMEOUT: Duration = Duration::from_secs(30);
const REMOVE_TIMEOUT: Duration = Duration::from_secs(5 * 60);
const STDOUT_LIMIT: usize = 4 * 1024 * 1024;
const STDERR_LIMIT: usize = 256 * 1024;
// Mount points below these prefixes disappear when a removable volume is unplugged.
#[cfg(unix)]
const REMOVABLE_VOLUME_PREFIXES: &[&str] = &["/Volumes", "/media", "/mnt", "/run/media"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WorktreeError {
    Cancelled,
    Command,
}

/// One block of `git worktree list --porcelain`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ListedWorktree {
    path: PathBuf,
    head: Option<String>,
    branch: Option<String>,
    bare: bool,
    locked: bool,
    prunable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct WorktreeCandidate {
    repository: PathBuf,
    path: PathBuf,
    branch: Option<String>,
    state: CleanupWorktreeState,
    bytes: u64,
    file_count: u64,
}

impl WorktreeCandidate {
    fn selectable(&self) -> bool {
        matches!(
            self.state,
            CleanupWorktreeState::Merged | CleanupWorktreeState::Stale
        )
    }
}

struct Git<'a> {
    executable: &'a ControlledExecutable,
    is_cancelled: &'a (dyn Fn() -> bool + Sync),
}

impl Git<'_> {
    /// Runs Git against one repository. The environment is isolated so `GIT_DIR`-style
    /// variables cannot redirect the command, `--no-optional-locks` keeps read-only queries from
    /// refreshing the index, and a configured file-system monitor is never started by a scan.
    fn run(
        &self,
        command_id: &'static str,
        directory: &Path,
        args: &[&str],
        timeout: Duration,
    ) -> Result<ControlledCommandOutput, WorktreeError> {
        let directory = directory.to_str().ok_or(WorktreeError::Command)?;
        let mut full = vec![
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "-C",
            directory,
        ];
        full.extend_from_slice(args);
        run_controlled_command(
            command_id,
            self.executable,
            &full,
            ControlledEnvironmentPolicy::Isolated,
            ControlledCommandLimits {
                timeout,
                stdout_bytes: STDOUT_LIMIT,
                stderr_bytes: STDERR_LIMIT,
            },
            self.is_cancelled,
        )
        .map_err(|error| match error {
            ControlledCommandError::Cancelled => WorktreeError::Cancelled,
            _ => WorktreeError::Command,
        })
    }

    fn text(
        &self,
        command_id: &'static str,
        directory: &Path,
        args: &[&str],
    ) -> Result<String, WorktreeError> {
        let output = self.run(command_id, directory, args, QUERY_TIMEOUT)?;
        if !output.status.success() {
            return Err(WorktreeError::Command);
        }
        String::from_utf8(output.stdout).map_err(|_| WorktreeError::Command)
    }

    fn list(&self, repository: &Path) -> Result<Vec<ListedWorktree>, WorktreeError> {
        let text = self.text(
            "git.worktree-list",
            repository,
            &["worktree", "list", "--porcelain"],
        )?;
        Ok(parse_worktree_list(&text))
    }
}

pub(super) fn preview(
    inventory: &SystemInventorySnapshot,
    project_roots: &[String],
    is_cancelled: &(dyn Fn() -> bool + Sync),
    report_path: &(dyn Fn(&Path) + Sync),
    report_files: &(dyn Fn(&Path, u64, u64) + Sync),
) -> ScanRuleResult {
    let started = Instant::now();
    let Some(executable) = inventory.capabilities.executable(EXECUTABLE_ALIASES) else {
        return unavailable_rule(
            if inventory.capabilities.executable_inventory_complete() {
                ScanItemStatus::NotApplicable
            } else {
                ScanItemStatus::Limited
            },
            started.elapsed().as_millis() as u64,
        );
    };
    let git = Git {
        executable: &executable,
        is_cancelled,
    };
    let repositories = discover_repositories(project_roots, is_cancelled);
    match discover_candidates(&git, &repositories, report_path, report_files) {
        Ok(candidates) => {
            log::info!(
                "git_linked_worktrees_preview_finished repository_count={} worktree_count={} selectable_count={} elapsed_ms={}",
                repositories.len(),
                candidates.len(),
                candidates.iter().filter(|candidate| candidate.selectable()).count(),
                started.elapsed().as_millis()
            );
            candidate_rule(candidates, started.elapsed().as_millis() as u64)
        }
        Err(error) => {
            log::warn!("git_linked_worktrees_preview_limited reason={error:?}");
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
    inventory: &SystemInventorySnapshot,
    project_roots: &[String],
    scope: Option<&SourceScope>,
    dry_run: bool,
    operation: &OperationGuard,
) -> CleanupActionResult {
    let Some(executable) = inventory.capabilities.executable(EXECUTABLE_ALIASES) else {
        return failed_action(0, CleanupActionReason::RequiredToolUnavailable);
    };
    let cancelled = || operation.cancelled().load(Ordering::Relaxed);
    let repositories = discover_repositories(project_roots, &cancelled);
    execute_for_repositories(
        &executable,
        &repositories,
        scope,
        dry_run,
        operation,
        &cancelled,
    )
}

fn execute_for_repositories(
    executable: &ControlledExecutable,
    repositories: &[PathBuf],
    scope: Option<&SourceScope>,
    dry_run: bool,
    operation: &OperationGuard,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> CleanupActionResult {
    let git = Git {
        executable,
        is_cancelled: cancelled,
    };
    // Execution never trusts the scan summary: the live classification below decides.
    let candidates = match discover_candidates(&git, repositories, &|_| {}, &|_, _, _| {}) {
        Ok(candidates) => candidates,
        Err(WorktreeError::Cancelled) => return failed_action(0, CleanupActionReason::Cancelled),
        Err(WorktreeError::Command) => {
            return failed_action(0, CleanupActionReason::PreflightFailed)
        }
    };
    if let Some(scope) = scope {
        if scope
            .validate_known_paths(candidates.iter().map(|candidate| candidate.path.as_path()))
            .is_err()
        {
            return failed_action(0, CleanupActionReason::PreflightFailed);
        }
    }
    // A worktree the user selected that is no longer eligible (for example it became dirty after
    // the scan) is reported as failed instead of being silently dropped.
    let mut failed_item_count = candidates
        .iter()
        .filter(|candidate| {
            !candidate.selectable()
                && scope.is_some_and(|scope| scope.explicitly_includes(&candidate.path))
        })
        .count() as u64;
    let selected = candidates
        .into_iter()
        .filter(|candidate| {
            candidate.selectable() && scope.is_none_or(|scope| scope.selects(&candidate.path))
        })
        .collect::<Vec<_>>();
    let expected_bytes = selected.iter().map(|candidate| candidate.bytes).sum();
    if dry_run {
        return completed_action(
            CleanupActionStatus::Previewed,
            false,
            expected_bytes,
            0,
            selected.len() as u64,
            failed_item_count,
        );
    }

    let mut released_bytes = 0_u64;
    let mut affected_item_count = 0_u64;
    let mut was_cancelled = false;
    let mut stale_by_repository: HashMap<&Path, Vec<&WorktreeCandidate>> = HashMap::new();
    for candidate in &selected {
        if operation.ensure_not_cancelled().is_err() {
            was_cancelled = true;
            break;
        }
        if candidate.state == CleanupWorktreeState::Stale {
            stale_by_repository
                .entry(candidate.repository.as_path())
                .or_default()
                .push(candidate);
            continue;
        }
        match remove_merged_worktree(&git, candidate) {
            Ok(()) => {
                released_bytes = released_bytes.saturating_add(candidate.bytes);
                affected_item_count += 1;
            }
            Err(WorktreeError::Cancelled) => {
                was_cancelled = true;
                break;
            }
            Err(WorktreeError::Command) => failed_item_count += 1,
        }
    }
    if !was_cancelled {
        for (repository, stale) in stale_by_repository {
            if operation.ensure_not_cancelled().is_err() {
                was_cancelled = true;
                break;
            }
            match prune_stale_worktrees(&git, repository, &stale) {
                Ok(pruned) => {
                    affected_item_count += pruned;
                    failed_item_count += stale.len() as u64 - pruned;
                }
                Err(WorktreeError::Cancelled) => {
                    was_cancelled = true;
                    break;
                }
                Err(WorktreeError::Command) => failed_item_count += stale.len() as u64,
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
        "git_linked_worktrees_clean_finished expected_bytes={expected_bytes} released_bytes={released_bytes} affected_worktrees={affected_item_count} failed_worktrees={failed_item_count} cancelled={was_cancelled}"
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

/// Classifies the worktree again immediately before removal because earlier removals in the same
/// run take time, and Git itself is the last guard: it refuses a dirty or locked tree without
/// `--force`. Success requires the directory to be gone afterwards.
fn remove_merged_worktree(
    git: &Git<'_>,
    candidate: &WorktreeCandidate,
) -> Result<(), WorktreeError> {
    let listed = git
        .list(&candidate.repository)?
        .into_iter()
        .find(|listed| listed.path == candidate.path)
        .ok_or(WorktreeError::Command)?;
    let state = classify(git, &candidate.repository, &listed, &mut HashMap::new())?;
    if state != CleanupWorktreeState::Merged {
        log::warn!(
            "git_linked_worktree_remove_blocked repository={} worktree={} state={state:?}",
            mangodisk_platform::diagnostics::text(&display_path(&candidate.repository)),
            mangodisk_platform::diagnostics::text(&display_path(&candidate.path)),
        );
        return Err(WorktreeError::Command);
    }
    let path = candidate.path.to_str().ok_or(WorktreeError::Command)?;
    let output = git.run(
        "git.worktree-remove",
        &candidate.repository,
        // Deliberately no `--force`: Git must refuse a tree that changed since classification.
        &["worktree", "remove", path],
        REMOVE_TIMEOUT,
    )?;
    let removed = output.status.success() && fs::symlink_metadata(&candidate.path).is_err();
    log::info!(
        "git_linked_worktree_remove_finished repository={} worktree={} removed={removed} stderr_bytes={} elapsed_ms={}",
        mangodisk_platform::diagnostics::text(&display_path(&candidate.repository)),
        mangodisk_platform::diagnostics::text(&display_path(&candidate.path)),
        output.stderr_bytes,
        output.elapsed_ms
    );
    if removed {
        Ok(())
    } else {
        Err(WorktreeError::Command)
    }
}

/// `git worktree prune` has no path filter: it drops every prunable entry of the repository.
/// That is metadata for directories that are already gone, so unselected stale entries of the
/// same repository disappear too. Returns how many of the selected entries vanished.
fn prune_stale_worktrees(
    git: &Git<'_>,
    repository: &Path,
    selected: &[&WorktreeCandidate],
) -> Result<u64, WorktreeError> {
    let live = git.list(repository)?;
    let mut still_stale = 0_usize;
    for candidate in selected {
        let Some(listed) = live.iter().find(|listed| listed.path == candidate.path) else {
            continue;
        };
        if classify(git, repository, listed, &mut HashMap::new())? == CleanupWorktreeState::Stale {
            still_stale += 1;
        }
    }
    if still_stale == 0 {
        return Ok(0);
    }
    let output = git.run(
        "git.worktree-prune",
        repository,
        &["worktree", "prune"],
        REMOVE_TIMEOUT,
    )?;
    if !output.status.success() {
        return Err(WorktreeError::Command);
    }
    let after = git.list(repository)?;
    let pruned = selected
        .iter()
        .filter(|candidate| after.iter().all(|listed| listed.path != candidate.path))
        .count() as u64;
    log::info!(
        "git_linked_worktree_prune_finished repository={} selected={} pruned={pruned} elapsed_ms={}",
        mangodisk_platform::diagnostics::text(&display_path(repository)),
        selected.len(),
        output.elapsed_ms
    );
    Ok(pruned)
}

/// Main repositories come from the persisted project-root index, the configured roots, and the
/// main repositories that Codex checkouts under `~/.codex/worktrees` point back to.
fn discover_repositories(
    configured_roots: &[String],
    is_cancelled: &(dyn Fn() -> bool + Sync),
) -> Vec<PathBuf> {
    let mut roots = project_root_index::load().unwrap_or_else(|error| {
        log::warn!(
            "git_linked_worktrees_project_index_unavailable error={}",
            mangodisk_platform::diagnostics::text(&error)
        );
        Vec::new()
    });
    roots.extend(configured_roots.iter().map(PathBuf::from));
    match codex_worktrees::home().and_then(|home| codex_worktrees::discover(&home, is_cancelled)) {
        Ok(checkouts) => roots.extend(checkouts),
        Err(error) => log::warn!(
            "git_linked_worktrees_codex_discovery_unavailable error={}",
            mangodisk_platform::diagnostics::text(&error)
        ),
    }
    let mut repositories: Vec<PathBuf> = Vec::new();
    for root in roots {
        if is_cancelled() {
            break;
        }
        let Some(repository) = main_repository(&root) else {
            continue;
        };
        if repositories
            .iter()
            .any(|known| current_platform().paths_equal(known, &repository))
        {
            continue;
        }
        if repositories.len() >= MAX_REPOSITORIES {
            log::warn!("git_linked_worktrees_repository_limit_reached limit={MAX_REPOSITORIES}");
            break;
        }
        repositories.push(repository);
    }
    repositories.sort();
    repositories
}

/// Resolves the working directory of the repository owning `root`, which may be a subdirectory
/// of a main checkout or a linked checkout (whose reciprocal Git pointers are validated).
fn main_repository(root: &Path) -> Option<PathBuf> {
    for ancestor in root.ancestors().take(MAX_REPOSITORY_ANCESTORS) {
        let Ok(metadata) = fs::symlink_metadata(ancestor.join(".git")) else {
            continue;
        };
        if is_link_like(&metadata) {
            return None;
        }
        if metadata.is_dir() {
            return Some(ancestor.to_path_buf());
        }
        // A linked checkout stores `<common>/worktrees/<name>` as its admin directory.
        let admin = codex_worktrees::linked_checkout_admin(ancestor)?;
        let common = admin.parent()?.parent()?;
        return if common.file_name().is_some_and(|name| name == ".git") {
            common.parent().map(Path::to_path_buf)
        } else {
            Some(common.to_path_buf())
        };
    }
    None
}

fn discover_candidates(
    git: &Git<'_>,
    repositories: &[PathBuf],
    report_path: &(dyn Fn(&Path) + Sync),
    report_files: &(dyn Fn(&Path, u64, u64) + Sync),
) -> Result<Vec<WorktreeCandidate>, WorktreeError> {
    let started = Instant::now();
    let mut candidates = Vec::new();
    for repository in repositories {
        if (git.is_cancelled)() {
            return Err(WorktreeError::Cancelled);
        }
        if started.elapsed() > DISCOVERY_BUDGET {
            // Rows found so far stay valid: execution re-classifies every one of them.
            log::warn!("git_linked_worktrees_discovery_budget_exhausted");
            break;
        }
        report_path(repository);
        let listed = match git.list(repository) {
            Ok(listed) => listed,
            Err(WorktreeError::Cancelled) => return Err(WorktreeError::Cancelled),
            Err(WorktreeError::Command) => {
                log::warn!(
                    "git_linked_worktrees_list_failed repository={}",
                    mangodisk_platform::diagnostics::text(&display_path(repository))
                );
                continue;
            }
        };
        let mut remote_cache = HashMap::new();
        // Git always lists the main worktree first; it is never a cleanup target.
        for listed in listed
            .into_iter()
            .skip(1)
            .take(MAX_WORKTREES_PER_REPOSITORY)
        {
            if (git.is_cancelled)() {
                return Err(WorktreeError::Cancelled);
            }
            let state = match classify(git, repository, &listed, &mut remote_cache) {
                Ok(state) => state,
                Err(WorktreeError::Cancelled) => return Err(WorktreeError::Cancelled),
                Err(WorktreeError::Command) => CleanupWorktreeState::Unknown,
            };
            let (bytes, file_count) = if state == CleanupWorktreeState::Stale {
                (0, 0)
            } else {
                report_path(&listed.path);
                let measured = measure_path_filtered(&listed.path, None, &|_, _| true);
                report_files(&listed.path, measured.file_count, measured.bytes);
                (measured.bytes, measured.file_count)
            };
            candidates.push(WorktreeCandidate {
                repository: repository.clone(),
                path: listed.path,
                branch: listed.branch,
                state,
                bytes,
                file_count,
            });
        }
    }
    candidates.sort_by(|left, right| {
        left.repository
            .cmp(&right.repository)
            .then_with(|| right.selectable().cmp(&left.selectable()))
            .then_with(|| right.bytes.cmp(&left.bytes))
            .then_with(|| left.path.cmp(&right.path))
    });
    Ok(candidates)
}

/// Decides the state of one linked worktree. The first failing condition wins, so a row always
/// carries the most actionable reason. `remote_cache` memoizes remote containment per commit.
fn classify(
    git: &Git<'_>,
    repository: &Path,
    listed: &ListedWorktree,
    remote_cache: &mut HashMap<String, bool>,
) -> Result<CleanupWorktreeState, WorktreeError> {
    if listed.locked {
        return Ok(CleanupWorktreeState::Locked);
    }
    match fs::symlink_metadata(&listed.path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(if volume_may_be_unmounted(&listed.path) {
                CleanupWorktreeState::Unknown
            } else {
                CleanupWorktreeState::Stale
            });
        }
        Err(_) => return Ok(CleanupWorktreeState::Unknown),
        Ok(_) if listed.prunable => return Ok(CleanupWorktreeState::Unknown),
        Ok(_) => {}
    }
    // Only a plain directory with a `.git` pointer file is a linked checkout we may hand to Git.
    let plain_checkout = codex_worktrees::real_directory(&listed.path)
        && fs::symlink_metadata(listed.path.join(".git"))
            .is_ok_and(|metadata| metadata.is_file() && !is_link_like(&metadata));
    if !plain_checkout || listed.bare || listed.path == repository {
        return Ok(CleanupWorktreeState::Unknown);
    }
    let status = git.text(
        "git.status",
        &listed.path,
        &["status", "--porcelain", "--untracked-files=normal"],
    )?;
    if !status.trim().is_empty() {
        return Ok(if status.lines().all(|line| line.starts_with("??")) {
            CleanupWorktreeState::Untracked
        } else {
            CleanupWorktreeState::Dirty
        });
    }
    let Some(head) = listed.head.as_deref().filter(|head| is_object_id(head)) else {
        return Ok(CleanupWorktreeState::NotOnRemote);
    };
    let on_remote = match remote_cache.get(head) {
        Some(known) => *known,
        None => {
            let contained = git
                .text(
                    "git.branch-contains",
                    repository,
                    &["branch", "-r", "--contains", head, "--format=%(refname)"],
                )?
                .lines()
                .any(|line| !line.trim().is_empty() && !line.trim_end().ends_with("/HEAD"));
            remote_cache.insert(head.to_string(), contained);
            contained
        }
    };
    if !on_remote {
        return Ok(CleanupWorktreeState::NotOnRemote);
    }
    if let Some(branch) = &listed.branch {
        let reference = format!("refs/heads/{branch}");
        let format = "--format=%(refname)%09%(upstream:track)";
        let tracking = git.text(
            "git.branch-tracking",
            repository,
            &["for-each-ref", format, &reference],
        )?;
        // `[gone]` means the upstream was deleted after a merge; HEAD is still on a remote.
        let ahead = tracking
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .any(|(name, track)| name == reference && track.contains("ahead"));
        if ahead {
            return Ok(CleanupWorktreeState::Unpushed);
        }
    }
    // `git worktree remove` also deletes ignored files, which Git does not count as dirty.
    if has_secret_like_ignored_files(git, &listed.path)? {
        return Ok(CleanupWorktreeState::LocalSecrets);
    }
    Ok(CleanupWorktreeState::Merged)
}

/// `--directory` collapses fully ignored directories (`node_modules/`, `target/`, `.venv/`) into
/// one entry, so the listing stays small and only top-level names and collapsed directory names
/// are inspected; files nested inside a collapsed directory are not visible by design.
fn has_secret_like_ignored_files(git: &Git<'_>, worktree: &Path) -> Result<bool, WorktreeError> {
    let listing = git.text(
        "git.ignored-files",
        worktree,
        &[
            "ls-files",
            "-z",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
        ],
    )?;
    Ok(listing.split('\0').any(is_secret_like_name))
}

fn is_secret_like_name(path: &str) -> bool {
    let name = path
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if name.is_empty() {
        return false;
    }
    if name == ".env" {
        return true;
    }
    if let Some(suffix) = name.strip_prefix(".env.") {
        return !matches!(suffix, "example" | "sample" | "template");
    }
    const SUFFIXES: &[&str] = &[
        ".pem",
        ".key",
        ".p12",
        ".pfx",
        ".keystore",
        ".sqlite",
        ".db",
    ];
    const PREFIXES: &[&str] = &["id_rsa", "id_ed25519", "credentials", "secrets"];
    SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
        || PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

/// A missing directory below a removable-volume mount point usually means the drive is
/// unplugged, not that the worktree was deleted, so its registration must be kept.
fn volume_may_be_unmounted(path: &Path) -> bool {
    #[cfg(unix)]
    {
        REMOVABLE_VOLUME_PREFIXES.iter().any(|prefix| {
            path.strip_prefix(prefix)
                .ok()
                .and_then(|rest| rest.components().next())
                .is_some_and(|volume| !Path::new(prefix).join(volume).exists())
        })
    }
    #[cfg(windows)]
    {
        path.ancestors().last().is_some_and(|root| !root.exists())
    }
}

fn is_object_id(value: &str) -> bool {
    matches!(value.len(), 40 | 64) && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn parse_worktree_list(text: &str) -> Vec<ListedWorktree> {
    let mut listed = Vec::new();
    let mut current: Option<ListedWorktree> = None;
    for line in text.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            listed.extend(current.take());
            current = Some(ListedWorktree {
                // Git for Windows prints `C:/repo/wt`; use native separators so the path
                // matches scan roots and user selections. A no-op on Unix.
                path: PathBuf::from(path.replace('/', std::path::MAIN_SEPARATOR_STR)),
                ..ListedWorktree::default()
            });
            continue;
        }
        let Some(entry) = current.as_mut() else {
            continue;
        };
        if let Some(head) = line.strip_prefix("HEAD ") {
            entry.head = Some(head.to_string());
        } else if let Some(branch) = line.strip_prefix("branch ") {
            entry.branch = Some(
                branch
                    .strip_prefix("refs/heads/")
                    .unwrap_or(branch)
                    .to_string(),
            );
        } else if line == "bare" {
            entry.bare = true;
        } else if line == "locked" || line.starts_with("locked ") {
            entry.locked = true;
        } else if line == "prunable" || line.starts_with("prunable ") {
            entry.prunable = true;
        }
    }
    listed.extend(current);
    listed
}

fn candidate_rule(candidates: Vec<WorktreeCandidate>, elapsed_ms: u64) -> ScanRuleResult {
    let merged = candidates
        .iter()
        .filter(|candidate| candidate.state == CleanupWorktreeState::Merged);
    // Only selectable rows count toward the rule total, so a partial selection never overstates
    // what removal can release.
    let bytes = merged.clone().map(|candidate| candidate.bytes).sum();
    let file_count = merged.map(|candidate| candidate.file_count).sum();
    let source_count = candidates.len() as u64;
    let selectable = candidates.iter().any(WorktreeCandidate::selectable);
    let sources = candidates
        .iter()
        .take(MAX_PREVIEW_SOURCES)
        .map(|candidate| CleanupSourceDetail {
            path: display_path(&candidate.path),
            bytes: candidate.bytes,
            file_count: candidate.file_count,
            modified_at_ms: None,
            block_reason: (!candidate.selectable()).then_some(CleanupSourceBlockReason::ReviewOnly),
            worktree: Some(CleanupWorktreeDetail {
                repository: display_path(&candidate.repository),
                branch: candidate.branch.clone(),
                state: candidate.state,
            }),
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
        action_kind: CleanupActionKind::Command,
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
        action_kind: CleanupActionKind::Command,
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
#[path = "git_linked_worktrees_tests.rs"]
mod tests;
