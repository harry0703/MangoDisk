//! Tests run against real temporary Git repositories: a repository, a bare remote, and one linked
//! worktree for every state the cleaner distinguishes.

use std::{collections::HashSet, process::Command, sync::OnceLock};

use super::*;
use crate::{
    cleanup::{
        source_selection::SourceSelectionPolicy, CleanupSourceSelection, CleanupSourceSelectionMode,
    },
    shared::operation::{test_operation_lock, CoordinatedOperationKind},
    system_inventory::SystemInventoryContext,
};

static GIT: OnceLock<ControlledExecutable> = OnceLock::new();

fn git_executable() -> &'static ControlledExecutable {
    GIT.get_or_init(|| {
        SystemInventoryContext::capture()
            .inventory
            .capabilities
            .executable(EXECUTABLE_ALIASES)
            .expect("git must be installed to run the linked worktree tests")
    })
}

fn git(directory: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=MangoDisk Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "protocol.file.allow=always",
        ])
        .current_dir(directory)
        .args(args)
        .output()
        .expect("git must start");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn commit_file(directory: &Path, name: &str, contents: &str) {
    fs::write(directory.join(name), contents).unwrap();
    git(directory, &["add", name]);
    git(directory, &["commit", "--quiet", "-m", name]);
}

/// Canonicalizes to resolve macOS `/var` -> `/private/var`, then drops the Windows verbatim
/// `\\?\` prefix: Git reads `\\?\C:\...` as a UNC host and prints worktrees without it.
fn fixture_base(root: &Path) -> PathBuf {
    PathBuf::from(crate::filesystem::metadata::display_path(
        &fs::canonicalize(root).unwrap(),
    ))
}

struct Fixture {
    root: tempfile::TempDir,
    repository: PathBuf,
}

impl Fixture {
    /// Creates `main` pushed to a bare remote plus one worktree per state:
    /// clean (merged), detached-pushed (merged), dirty, untracked, unpushed, ahead, locked,
    /// detached-local, and gone (directory deleted so Git marks it prunable).
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let base = fixture_base(root.path());
        let remote = base.join("remote.git");
        let repository = base.join("repository");
        fs::create_dir_all(&remote).unwrap();
        fs::create_dir_all(&repository).unwrap();
        git(
            &remote,
            &["init", "--quiet", "--bare", "--initial-branch=main"],
        );
        git(&repository, &["init", "--quiet", "--initial-branch=main"]);
        commit_file(&repository, "README.md", "base\n");
        commit_file(&repository, ".gitignore", ".env\n.env.*\nnode_modules/\n");
        git(
            &repository,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        git(&repository, &["push", "--quiet", "-u", "origin", "main"]);

        let add = |name: &str, extra: &[&str]| {
            let path = base.join(name);
            let mut args = vec!["worktree", "add", "--quiet"];
            args.extend_from_slice(extra);
            args.push(path.to_str().unwrap());
            git(&repository, &args);
            path
        };
        add("wt-clean", &["-b", "feat-clean"]);
        add("wt-detached-pushed", &["--detach"]);
        let dirty = add("wt-dirty", &["-b", "feat-dirty"]);
        fs::write(dirty.join("README.md"), "changed\n").unwrap();
        let untracked = add("wt-untracked", &["-b", "feat-untracked"]);
        fs::write(untracked.join("scratch.txt"), "notes\n").unwrap();
        let unpushed = add("wt-unpushed", &["-b", "feat-unpushed"]);
        commit_file(&unpushed, "local.txt", "local\n");
        let detached_local = add("wt-detached-local", &["--detach"]);
        commit_file(&detached_local, "orphan.txt", "orphan\n");
        let secret = add("wt-secret", &["-b", "feat-secret"]);
        fs::write(secret.join(".env"), "TOKEN=placeholder\n").unwrap();
        // Ignored example files and collapsed dependency directories do not block removal.
        let ignored_clean = add("wt-ignored-clean", &["-b", "feat-ignored-clean"]);
        fs::write(ignored_clean.join(".env.example"), "TOKEN=\n").unwrap();
        fs::create_dir_all(ignored_clean.join("node_modules/pkg")).unwrap();
        fs::write(ignored_clean.join("node_modules/pkg/index.js"), "x\n").unwrap();
        add("wt-locked", &["-b", "feat-locked"]);
        git(
            &repository,
            &["worktree", "lock", base.join("wt-locked").to_str().unwrap()],
        );
        let gone = add("wt-gone", &["-b", "feat-gone"]);
        fs::remove_dir_all(gone).unwrap();

        // `ahead` has an upstream that lags behind HEAD, while HEAD itself already reached
        // origin/main: contained in a remote branch but ahead of its own upstream.
        let ahead = add("wt-ahead", &["-b", "feat-ahead"]);
        commit_file(&ahead, "first.txt", "first\n");
        git(&ahead, &["push", "--quiet", "-u", "origin", "feat-ahead"]);
        commit_file(&ahead, "second.txt", "second\n");
        git(&ahead, &["push", "--quiet", "origin", "HEAD:main"]);

        Self { root, repository }
    }

    fn path(&self, name: &str) -> PathBuf {
        fixture_base(self.root.path()).join(name)
    }

    fn candidates(&self) -> Vec<WorktreeCandidate> {
        let git = Git {
            executable: git_executable(),
            is_cancelled: &|| false,
        };
        discover_candidates(
            &git,
            std::slice::from_ref(&self.repository),
            &|_| {},
            &|_, _, _| {},
        )
        .unwrap()
    }

    fn state(candidates: &[WorktreeCandidate], name: &str) -> CleanupWorktreeState {
        candidates
            .iter()
            .find(|candidate| {
                candidate
                    .path
                    .file_name()
                    .is_some_and(|value| value == name)
            })
            .unwrap_or_else(|| panic!("{name} must be listed"))
            .state
    }

    fn execute(&self, scope: Option<&SourceScope>, dry_run: bool) -> CleanupActionResult {
        let _lock = test_operation_lock();
        let operation = OperationGuard::start(CoordinatedOperationKind::Cleanup).unwrap();
        let result = execute_for_repositories(
            git_executable(),
            std::slice::from_ref(&self.repository),
            scope,
            dry_run,
            &operation,
            &|| false,
        );
        operation.complete();
        result
    }
}

#[test]
fn every_linked_worktree_state_is_classified_and_only_merged_or_stale_is_selectable() {
    let fixture = Fixture::new();
    let candidates = fixture.candidates();
    let expected = [
        ("wt-clean", CleanupWorktreeState::Merged),
        ("wt-detached-pushed", CleanupWorktreeState::Merged),
        ("wt-secret", CleanupWorktreeState::LocalSecrets),
        ("wt-ignored-clean", CleanupWorktreeState::Merged),
        ("wt-dirty", CleanupWorktreeState::Dirty),
        ("wt-untracked", CleanupWorktreeState::Untracked),
        ("wt-unpushed", CleanupWorktreeState::NotOnRemote),
        ("wt-detached-local", CleanupWorktreeState::NotOnRemote),
        ("wt-ahead", CleanupWorktreeState::Unpushed),
        ("wt-locked", CleanupWorktreeState::Locked),
        ("wt-gone", CleanupWorktreeState::Stale),
    ];
    assert_eq!(
        candidates.len(),
        expected.len(),
        "the main worktree must be skipped"
    );
    for (name, state) in expected {
        assert_eq!(Fixture::state(&candidates, name), state, "{name}");
    }
    assert!(candidates
        .iter()
        .all(|candidate| candidate.path != fixture.repository));

    let rule = candidate_rule(candidates, 1);
    assert!(rule.selectable);
    assert_eq!(rule.status, ScanItemStatus::Found);
    assert!(!rule.default_selected && !rule.recommended_selected);
    let selectable_paths = rule
        .sources
        .iter()
        .filter(|source| source.block_reason.is_none())
        .map(|source| source.path.clone())
        .collect::<HashSet<_>>();
    assert_eq!(
        selectable_paths,
        HashSet::from([
            display_path(&fixture.path("wt-clean")),
            display_path(&fixture.path("wt-detached-pushed")),
            display_path(&fixture.path("wt-ignored-clean")),
            display_path(&fixture.path("wt-gone")),
        ])
    );
    for source in &rule.sources {
        let detail = source
            .worktree
            .as_ref()
            .expect("every row carries worktree detail");
        assert_eq!(detail.repository, display_path(&fixture.repository));
        assert_eq!(
            source.block_reason == Some(CleanupSourceBlockReason::ReviewOnly),
            !matches!(
                detail.state,
                CleanupWorktreeState::Merged | CleanupWorktreeState::Stale
            )
        );
    }
    let clean = rule
        .sources
        .iter()
        .find(|source| source.path == display_path(&fixture.path("wt-clean")))
        .unwrap();
    assert_eq!(
        clean.worktree.as_ref().unwrap().branch.as_deref(),
        Some("feat-clean")
    );
    assert!(clean.bytes > 0);
    let merged_bytes = rule
        .sources
        .iter()
        .filter(|source| source.worktree.as_ref().unwrap().state == CleanupWorktreeState::Merged)
        .map(|source| source.bytes)
        .sum::<u64>();
    assert_eq!(
        rule.bytes, merged_bytes,
        "rule bytes count selectable rows only"
    );
}

#[test]
fn execution_removes_clean_pushed_worktrees_and_prunes_stale_entries_only() {
    let fixture = Fixture::new();
    let dry_run = fixture.execute(None, true);
    assert_eq!(dry_run.status, CleanupActionStatus::Previewed);
    assert_eq!(dry_run.affected_item_count, 4);
    assert!(fixture.path("wt-clean").exists());

    let result = fixture.execute(None, false);
    assert_eq!(result.status, CleanupActionStatus::Completed, "{result:?}");
    assert_eq!(result.affected_item_count, 4);
    assert_eq!(result.failed_item_count, 0);
    assert!(result.released_bytes > 0);

    for removed in ["wt-clean", "wt-detached-pushed", "wt-ignored-clean"] {
        assert!(!fixture.path(removed).exists(), "{removed} must be removed");
    }
    for kept in [
        "wt-dirty",
        "wt-secret",
        "wt-untracked",
        "wt-unpushed",
        "wt-detached-local",
        "wt-ahead",
        "wt-locked",
    ] {
        assert!(fixture.path(kept).exists(), "{kept} must be kept");
    }
    let remaining = git(&fixture.repository, &["worktree", "list", "--porcelain"]);
    assert!(
        !remaining.contains("wt-gone"),
        "the stale entry must be pruned"
    );
    assert!(!remaining.contains("wt-clean"));
    assert!(remaining.contains("wt-dirty"));
    // Branches are never deleted.
    let branches = git(&fixture.repository, &["branch", "--list", "feat-clean"]);
    assert!(branches.contains("feat-clean"));

    let again = fixture.candidates();
    assert!(again.iter().all(|candidate| !candidate.selectable()));
}

#[test]
fn worktree_that_became_dirty_after_the_scan_is_not_removed() {
    let fixture = Fixture::new();
    let scanned = fixture.candidates();
    let clean_path = fixture.path("wt-clean");
    fs::write(clean_path.join("README.md"), "edited after the scan\n").unwrap();

    // The in-flight guard re-checks the live state even when the caller holds a stale candidate.
    let git = Git {
        executable: git_executable(),
        is_cancelled: &|| false,
    };
    let stale_candidate = scanned
        .iter()
        .find(|candidate| candidate.path == clean_path)
        .unwrap();
    assert!(remove_merged_worktree(&git, stale_candidate).is_err());
    assert!(clean_path.join("README.md").exists());

    // A selection that names the now-dirty worktree is reported as failed, not dropped.
    let selected = HashSet::from([CLEANER_ID.to_string()]);
    let policy = SourceSelectionPolicy::from_request(
        &selected,
        &[CleanupSourceSelection {
            rule_id: CLEANER_ID.to_string(),
            mode: CleanupSourceSelectionMode::Include,
            paths: vec![display_path(&clean_path)],
        }],
    )
    .unwrap();
    let result = fixture.execute(policy.scope(CLEANER_ID), false);
    assert_eq!(result.status, CleanupActionStatus::Failed, "{result:?}");
    assert_eq!(result.affected_item_count, 0);
    assert_eq!(result.failed_item_count, 1);
    assert!(clean_path.join("README.md").exists());
    assert_eq!(
        fs::read_to_string(clean_path.join("README.md")).unwrap(),
        "edited after the scan\n"
    );
}

#[test]
fn source_selection_limits_removal_to_named_worktrees() {
    let fixture = Fixture::new();
    let selected = HashSet::from([CLEANER_ID.to_string()]);
    let policy = SourceSelectionPolicy::from_request(
        &selected,
        &[CleanupSourceSelection {
            rule_id: CLEANER_ID.to_string(),
            mode: CleanupSourceSelectionMode::Include,
            paths: vec![display_path(&fixture.path("wt-clean"))],
        }],
    )
    .unwrap();
    let result = fixture.execute(policy.scope(CLEANER_ID), false);
    assert_eq!(result.status, CleanupActionStatus::Completed, "{result:?}");
    assert_eq!(result.affected_item_count, 1);
    assert!(!fixture.path("wt-clean").exists());
    assert!(fixture.path("wt-detached-pushed").exists());
}

#[test]
fn list_parser_reads_branch_detached_locked_prunable_and_bare_entries() {
    let listed = parse_worktree_list(
        "worktree /repo\nHEAD aaaa\nbranch refs/heads/main\n\n\
         worktree /repo-wt\nHEAD bbbb\ndetached\nlocked in use\n\n\
         worktree /gone\nHEAD cccc\nbranch refs/heads/feat/x\nprunable gitdir file points to non-existent location\n\n\
         worktree /bare.git\nbare\n",
    );
    assert_eq!(listed.len(), 4);
    assert_eq!(listed[0].branch.as_deref(), Some("main"));
    assert!(listed[1].locked && listed[1].branch.is_none());
    assert!(listed[2].prunable);
    assert_eq!(listed[2].branch.as_deref(), Some("feat/x"));
    assert!(listed[3].bare);
}

#[test]
fn repository_is_resolved_from_a_root_subdirectory_and_a_linked_checkout() {
    let fixture = Fixture::new();
    let nested = fixture.repository.join("packages/app");
    fs::create_dir_all(&nested).unwrap();
    assert_eq!(
        main_repository(&fixture.repository),
        Some(fixture.repository.clone())
    );
    assert_eq!(main_repository(&nested), Some(fixture.repository.clone()));
    assert_eq!(
        main_repository(&fixture.path("wt-clean")),
        Some(fixture.repository.clone())
    );
    assert_eq!(
        main_repository(fixture.root.path().join("missing").as_path()),
        None
    );
}

#[test]
fn missing_git_inventory_is_not_applicable_or_limited() {
    let inventory = SystemInventorySnapshot::fixture(Vec::new(), true);
    let rule = preview(&inventory, &[], &|| false, &|_| {}, &|_, _, _| {});
    assert_eq!(rule.status, ScanItemStatus::NotApplicable);
    assert!(!rule.selectable);
    assert_eq!(limited_rule().status, ScanItemStatus::Limited);
}

/// Read-only scan of the real machine: uses the project-root index, Codex checkouts, and the
/// repositories directly below `~/VSCodeProjects`. It never removes anything.
#[test]
#[ignore = "inspects real repositories on the current host"]
fn real_machine_scan_lists_linked_worktrees_read_only() {
    let _lock = test_operation_lock();
    let projects = current_platform()
        .user_directories()
        .unwrap()
        .home_directory()
        .join("VSCodeProjects");
    let roots = fs::read_dir(projects)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let repositories = discover_repositories(&roots, &|| false);
    let git = Git {
        executable: git_executable(),
        is_cancelled: &|| false,
    };
    let candidates = discover_candidates(&git, &repositories, &|_| {}, &|_, _, _| {}).unwrap();
    println!("repositories={}", repositories.len());
    for candidate in &candidates {
        println!(
            "{:?}\t{}\t{}\t{}\t{}",
            candidate.state,
            candidate.bytes,
            candidate.branch.as_deref().unwrap_or("-"),
            display_path(&candidate.repository),
            display_path(&candidate.path)
        );
    }
}

#[test]
fn secret_like_ignored_names_are_recognized_and_examples_are_not() {
    for name in [
        ".env",
        ".env.local",
        "config/.ENV.production",
        "server.pem",
        "a/b/tls.key",
        "cert.p12",
        "cert.pfx",
        "release.keystore",
        "id_rsa",
        "id_ed25519.pub",
        "credentials.json",
        "secrets/",
        "data.sqlite",
        "app.db",
    ] {
        assert!(is_secret_like_name(name), "{name}");
    }
    for name in [
        "",
        ".env.example",
        ".env.sample",
        ".env.template",
        "node_modules/",
        "target/",
        ".venv/",
        "environment.ts",
        "dist/",
    ] {
        assert!(!is_secret_like_name(name), "{name}");
    }
}

#[test]
fn local_secret_that_appeared_after_the_scan_blocks_removal() {
    let fixture = Fixture::new();
    let scanned = fixture.candidates();
    let clean_path = fixture.path("wt-clean");
    fs::write(clean_path.join(".env"), "TOKEN=placeholder\n").unwrap();

    let git = Git {
        executable: git_executable(),
        is_cancelled: &|| false,
    };
    let candidate = scanned
        .iter()
        .find(|candidate| candidate.path == clean_path)
        .unwrap();
    assert!(remove_merged_worktree(&git, candidate).is_err());
    assert!(clean_path.join(".env").exists());

    let result = fixture.execute(None, false);
    assert!(clean_path.join(".env").exists());
    assert_eq!(result.status, CleanupActionStatus::Completed, "{result:?}");
}
