//! Forgotten AI-agent CLI sessions and their MCP-server process trees.
//!
//! Detection is deliberately conservative: a tree is reported only when its root
//! matches a known agent CLI or MCP server, is old, does not run under any
//! application bundle, and consumed almost no CPU during a short sampling window.
//! Classification and tree building are pure over process snapshots; the service
//! only owns sampling, the clock, and logging.
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use mangodisk_platform::process_tree::{self, ProcessRecord, ProcessRef};
use serde::Serialize;

use super::stale_agent_termination;
use crate::{CoreError, CoreResult};

pub const STALE_AGENT_SESSIONS_SCHEMA_VERSION: u32 = 1;
/// A session younger than this is presumed to be in active use.
pub const STALE_SESSION_MIN_AGE: Duration = Duration::from_secs(3 * 24 * 60 * 60);
/// Delay between the two CPU samples that decide whether a tree is idle.
pub const IDLE_SAMPLE_INTERVAL: Duration = Duration::from_secs(1);
/// Total CPU time a tree may consume during the sampling window and still count as idle.
pub const IDLE_CPU_GROWTH_LIMIT_MS: u64 = 1_000;
const MAX_TREE_PROCESSES: usize = 512;
const MAX_ANCESTOR_DEPTH: usize = 64;
const MAX_ROOT_COMMAND_CHARS: usize = 160;
const MAX_CHILD_COMMAND_CHARS: usize = 120;
/// Only the program and its first arguments identify an MCP server; later arguments are data.
const MCP_ARGUMENT_WINDOW: usize = 5;
const MAX_ARGUMENT_CHARS: usize = 512;

const AGENT_CLI_NAMES: &[(&str, AgentRootKind)] = &[
    ("claude", AgentRootKind::Claude),
    ("codex", AgentRootKind::Codex),
    ("gemini", AgentRootKind::Gemini),
    ("aider", AgentRootKind::Aider),
    ("opencode", AgentRootKind::Opencode),
    ("cursor-agent", AgentRootKind::CursorAgent),
];
/// Interpreters whose first argument is the script that names the program.
const SCRIPT_INTERPRETERS: &[&str] = &[
    "node", "nodejs", "bun", "deno", "python", "python3", "uv", "uvx", "npx", "tsx",
];
/// MCP servers that do not carry `mcp` in their package or script name.
const KNOWN_MCP_PACKAGES: &[&str] = &["desktop-commander"];
const KNOWN_MCP_EXECUTABLES: &[&str] = &["node_repl"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentRootKind {
    Claude,
    Codex,
    Gemini,
    Aider,
    Opencode,
    CursorAgent,
    McpServer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaleAgentProcess {
    pub pid: u32,
    pub parent_pid: u32,
    pub name: String,
    pub command: String,
    pub resident_bytes: u64,
    /// Distance from the session root; the root is 0.
    pub depth: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaleAgentSession {
    pub root_pid: u32,
    /// Start time of the root in milliseconds; with the PID it names this exact session.
    pub root_started_at_ms: u64,
    pub kind: AgentRootKind,
    pub command: String,
    pub age_seconds: u64,
    pub child_count: u64,
    pub resident_bytes: u64,
    /// Root first, then descendants ordered by depth.
    pub processes: Vec<StaleAgentProcess>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaleAgentSessionsResult {
    pub schema_version: u32,
    /// False on platforms without a process-tree implementation.
    pub supported: bool,
    pub sessions: Vec<StaleAgentSession>,
    pub elapsed_ms: u64,
}

/// A session together with the exact process identities that may be signalled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DetectedSession {
    pub(crate) session: StaleAgentSession,
    /// Deepest processes first, so children are signalled before their parents.
    pub(crate) leaves_first: Vec<ProcessRef>,
}

/// Process tree that passed every rule except the idle check.
#[derive(Debug, Clone)]
pub(crate) struct CandidateTree {
    kind: AgentRootKind,
    root: ProcessRef,
    age: Duration,
    /// `(depth, process)` in breadth-first order, root first.
    members: Vec<(u32, ProcessRecord)>,
}

pub struct StaleAgentSessionService;

impl StaleAgentSessionService {
    pub fn scan() -> CoreResult<StaleAgentSessionsResult> {
        let started = Instant::now();
        let sessions = detect()?
            .into_iter()
            .map(|detected| detected.session)
            .collect::<Vec<_>>();
        let elapsed_ms = started.elapsed().as_millis() as u64;
        log::info!(
            "stale_agent_sessions_scanned supported={} session_count={} elapsed_ms={elapsed_ms}",
            process_tree::SUPPORTED,
            sessions.len()
        );
        Ok(StaleAgentSessionsResult {
            schema_version: STALE_AGENT_SESSIONS_SCHEMA_VERSION,
            supported: process_tree::SUPPORTED,
            sessions,
            elapsed_ms,
        })
    }

    /// Terminates the tree that is, right now, a stale session with this exact root.
    ///
    /// Detection runs again so the command cannot be pointed at a process that is
    /// not currently a stale agent session.
    pub fn terminate(
        root_pid: u32,
        root_started_at_ms: u64,
    ) -> CoreResult<stale_agent_termination::SessionTerminationResult> {
        let detected = detect()?
            .into_iter()
            .find(|detected| {
                detected.session.root_pid == root_pid
                    && detected.session.root_started_at_ms == root_started_at_ms
            })
            .ok_or_else(|| {
                CoreError::operation_failed("the session is no longer a stale agent session")
            })?;
        Ok(stale_agent_termination::terminate(&detected))
    }
}

fn detect() -> CoreResult<Vec<DetectedSession>> {
    let first = process_tree::snapshot()?;
    let candidates = candidate_trees(&first, now_micros(), std::process::id());
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    std::thread::sleep(IDLE_SAMPLE_INTERVAL);
    let second = process_tree::snapshot()?;
    Ok(confirm_idle(candidates, &second))
}

fn now_micros() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_micros() as u64)
}

/// Finds old agent trees outside application bundles from one snapshot.
pub(crate) fn candidate_trees(
    snapshot: &[ProcessRecord],
    now_micros: u64,
    own_pid: u32,
) -> Vec<CandidateTree> {
    let by_pid = snapshot
        .iter()
        .map(|record| (record.pid, record))
        .collect::<HashMap<_, _>>();
    let mut children: HashMap<u32, Vec<&ProcessRecord>> = HashMap::new();
    for record in snapshot {
        children.entry(record.ppid).or_default().push(record);
    }
    let own_chain = ancestor_pids(own_pid, &by_pid)
        .into_iter()
        .chain([own_pid])
        .collect::<HashSet<_>>();

    let mut trees = Vec::new();
    for record in snapshot {
        let Some(kind) = classify_root(record) else {
            continue;
        };
        // PID 1 and MangoDisk's own lineage are never candidates.
        if record.pid <= 1 || own_chain.contains(&record.pid) || !record.owned_by_current_user {
            continue;
        }
        let ancestors = ancestor_pids(record.pid, &by_pid);
        // The topmost agent or MCP process owns the whole tree.
        if ancestors.iter().any(|pid| {
            by_pid
                .get(pid)
                .is_some_and(|ancestor| classify_root(ancestor).is_some())
        }) {
            continue;
        }
        if !ancestors_allow_session(&ancestors, &by_pid) {
            continue;
        }
        let age = Duration::from_micros(now_micros.saturating_sub(record.started_at_micros));
        if age < STALE_SESSION_MIN_AGE {
            continue;
        }
        let Some(members) = collect_members(record, &children) else {
            continue;
        };
        trees.push(CandidateTree {
            kind,
            root: process_ref(record),
            age,
            members,
        });
    }
    trees
}

/// Keeps trees whose members and CPU time were unchanged enough between two samples.
pub(crate) fn confirm_idle(
    candidates: Vec<CandidateTree>,
    later: &[ProcessRecord],
) -> Vec<DetectedSession> {
    let later_by_pid = later
        .iter()
        .map(|record| (record.pid, record))
        .collect::<HashMap<_, _>>();
    let mut children: HashMap<u32, Vec<&ProcessRecord>> = HashMap::new();
    for record in later {
        children.entry(record.ppid).or_default().push(record);
    }
    let mut sessions = candidates
        .into_iter()
        .filter(|tree| {
            let Some(root_later) = later_by_pid.get(&tree.root.pid) else {
                return false;
            };
            if process_ref(root_later) != tree.root {
                return false;
            }
            // A new or vanished child is activity, and unreadable counters are not idleness.
            let Some(later_members) = collect_members(root_later, &children) else {
                return false;
            };
            let identities = |members: &[(u32, ProcessRecord)]| {
                members
                    .iter()
                    .map(|(_, record)| process_ref(record))
                    .collect::<HashSet<_>>()
            };
            if identities(&tree.members) != identities(&later_members) {
                return false;
            }
            let later_cpu = later_members
                .iter()
                .map(|(_, record)| (record.pid, record.cpu_time_ms))
                .collect::<HashMap<_, _>>();
            let mut growth = 0u64;
            for (_, record) in &tree.members {
                let (Some(before), Some(Some(after))) =
                    (record.cpu_time_ms, later_cpu.get(&record.pid))
                else {
                    return false;
                };
                growth = growth.saturating_add(after.saturating_sub(before));
            }
            growth < IDLE_CPU_GROWTH_LIMIT_MS
        })
        .map(into_detected)
        .collect::<Vec<_>>();
    sessions.sort_by(|left, right| {
        right
            .session
            .age_seconds
            .cmp(&left.session.age_seconds)
            .then(left.session.root_pid.cmp(&right.session.root_pid))
    });
    sessions
}

fn into_detected(tree: CandidateTree) -> DetectedSession {
    let root = &tree.members[0].1;
    let mut leaves_first = tree
        .members
        .iter()
        .map(|(depth, record)| (*depth, process_ref(record)))
        .collect::<Vec<_>>();
    // Stable, so siblings keep their breadth-first order.
    leaves_first.sort_by_key(|(depth, _)| std::cmp::Reverse(*depth));
    let session = StaleAgentSession {
        root_pid: root.pid,
        root_started_at_ms: root.started_at_micros / 1_000,
        kind: tree.kind,
        command: display_command(root, MAX_ROOT_COMMAND_CHARS),
        age_seconds: tree.age.as_secs(),
        child_count: tree.members.len() as u64 - 1,
        resident_bytes: tree
            .members
            .iter()
            .map(|(_, record)| record.resident_bytes)
            .sum(),
        processes: tree
            .members
            .iter()
            .map(|(depth, record)| StaleAgentProcess {
                pid: record.pid,
                parent_pid: record.ppid,
                name: record.name.clone(),
                command: display_command(
                    record,
                    if *depth == 0 {
                        MAX_ROOT_COMMAND_CHARS
                    } else {
                        MAX_CHILD_COMMAND_CHARS
                    },
                ),
                resident_bytes: record.resident_bytes,
                depth: *depth,
            })
            .collect(),
    };
    DetectedSession {
        session,
        leaves_first: leaves_first
            .into_iter()
            .map(|(_, process)| process)
            .collect(),
    }
}

fn process_ref(record: &ProcessRecord) -> ProcessRef {
    ProcessRef {
        pid: record.pid,
        started_at_micros: record.started_at_micros,
    }
}

/// Parent PIDs from the direct parent upward; stops at a gap, a cycle, or PID 0.
fn ancestor_pids(pid: u32, by_pid: &HashMap<u32, &ProcessRecord>) -> Vec<u32> {
    let mut chain = Vec::new();
    let mut seen = HashSet::from([pid]);
    let mut current = by_pid.get(&pid).map(|record| record.ppid);
    while let Some(parent) = current {
        if parent == 0 || chain.len() >= MAX_ANCESTOR_DEPTH || !seen.insert(parent) {
            break;
        }
        chain.push(parent);
        current = by_pid.get(&parent).map(|record| record.ppid);
    }
    chain
}

/// Programs that mark a user-driven terminal session between a process and its application.
const TERMINAL_LAYER_NAMES: &[&str] = &["zsh", "bash", "fish", "sh", "login", "tmux", "screen"];

/// Decides whether the ancestor chain leaves a session eligible.
///
/// A process hosted directly by a GUI application (Claude, ChatGPT, an editor helper)
/// belongs to that application and is excluded. When an interactive shell, `login`,
/// `tmux`, or `screen` sits between the process and the nearest application, a person
/// started it in a terminal, so it is eligible: a forgotten foreground session is the
/// case this feature exists for. A current-user ancestor with an unreadable image fails closed.
fn ancestors_allow_session(ancestors: &[u32], by_pid: &HashMap<u32, &ProcessRecord>) -> bool {
    let mut terminal_layer = false;
    for pid in ancestors {
        let Some(ancestor) = by_pid.get(pid) else {
            continue;
        };
        match &ancestor.executable {
            Some(path) if inside_application_bundle(path) => return terminal_layer,
            Some(_) => terminal_layer |= is_terminal_layer(ancestor),
            None if ancestor.owned_by_current_user => return false,
            None => {}
        }
    }
    true
}

/// Interactive shells and multiplexers only: `sh -c "…"` wrappers that applications
/// use to launch helpers are not a person's terminal.
fn is_terminal_layer(record: &ProcessRecord) -> bool {
    let program = record
        .executable
        .as_deref()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| record.name.clone());
    let program = program.trim_start_matches('-');
    if !TERMINAL_LAYER_NAMES.contains(&program) {
        return false;
    }
    let runs_one_command = record.args.iter().skip(1).any(|argument| {
        argument.starts_with('-') && !argument.starts_with("--") && argument.contains('c')
    });
    !runs_one_command
}

fn inside_application_bundle(path: &Path) -> bool {
    path.to_string_lossy().contains(".app/Contents/")
}

/// Root plus current-user descendants with their depth, or `None` when the tree is implausibly large.
fn collect_members(
    root: &ProcessRecord,
    children: &HashMap<u32, Vec<&ProcessRecord>>,
) -> Option<Vec<(u32, ProcessRecord)>> {
    let mut members = vec![(0, root.clone())];
    let mut seen = HashSet::from([root.pid]);
    let mut index = 0;
    while index < members.len() {
        let (depth, pid) = (members[index].0, members[index].1.pid);
        index += 1;
        for child in children.get(&pid).into_iter().flatten() {
            if child.owned_by_current_user && seen.insert(child.pid) {
                members.push((depth + 1, (*child).clone()));
                if members.len() > MAX_TREE_PROCESSES {
                    return None;
                }
            }
        }
    }
    Some(members)
}

/// Names the agent or MCP family of a process that could own a session.
///
/// A process running inside an application bundle is a GUI application or its
/// helper and is never a root, even when its executable is named like an agent.
pub(crate) fn classify_root(record: &ProcessRecord) -> Option<AgentRootKind> {
    if record
        .executable
        .as_deref()
        .is_some_and(inside_application_bundle)
    {
        return None;
    }
    let program = record
        .executable
        .as_deref()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| record.name.clone());
    let argv0 = record.args.first().map(|arg| program_name(arg));
    let script = argv0
        .as_deref()
        .filter(|name| is_script_interpreter(name))
        .and_then(|_| record.args.get(1))
        .map(|arg| program_name(arg));
    let names = [Some(program_name(&program)), argv0, script];
    for name in names.iter().flatten() {
        if let Some((_, kind)) = AGENT_CLI_NAMES.iter().find(|(known, _)| known == name) {
            return Some(*kind);
        }
    }
    let is_mcp = KNOWN_MCP_EXECUTABLES.contains(&program.as_str())
        || record
            .args
            .iter()
            .take(MCP_ARGUMENT_WINDOW)
            .any(|arg| is_mcp_argument(arg));
    is_mcp.then_some(AgentRootKind::McpServer)
}

/// Lower-case base name without a script extension: `/x/bin/codex.js` becomes `codex`.
fn program_name(value: &str) -> String {
    let base = value.rsplit('/').next().unwrap_or(value);
    let base = [".js", ".mjs", ".cjs", ".py", ".ts"]
        .iter()
        .find_map(|extension| base.strip_suffix(extension))
        .unwrap_or(base);
    base.to_string()
}

fn is_script_interpreter(name: &str) -> bool {
    SCRIPT_INTERPRETERS.contains(&name) || name.starts_with("python3.")
}

fn is_mcp_argument(argument: &str) -> bool {
    if argument.len() > MAX_ARGUMENT_CHARS {
        return false;
    }
    if argument == "--mcp" {
        return true;
    }
    argument.contains("@modelcontextprotocol/")
        || argument.split('/').any(|segment| {
            // `pkg-mcp@1.2` and `pkg-mcp@latest` name the same package.
            let package = segment
                .rsplit_once('@')
                .filter(|(name, _)| !name.is_empty())
                .map_or(segment, |(name, _)| name);
            let package = package.strip_suffix(".py").unwrap_or(package);
            package.ends_with("-mcp")
                || package.starts_with("mcp-")
                || package.starts_with("mcp_server")
                || KNOWN_MCP_PACKAGES.contains(&package)
        })
}

fn display_command(record: &ProcessRecord, limit: usize) -> String {
    let command = if record.args.is_empty() {
        record.name.clone()
    } else {
        redact_arguments(&record.args).join(" ")
    };
    let mut characters = command.chars();
    let shown = characters.by_ref().take(limit).collect::<String>();
    if characters.next().is_some() {
        format!("{shown}…")
    } else {
        shown
    }
}

const REDACTION: &str = "•••";
const SECRET_FLAG_FRAGMENTS: &[&str] = &["token", "api-key", "apikey", "password", "secret"];
const SECRET_VARIABLE_SUFFIXES: &[&str] = &["TOKEN", "KEY", "SECRET"];

/// Hides credentials in command lines before they reach the UI: values of secret-looking
/// flags (`--x=v` and `--x v`), `NAME_TOKEN=v` style assignments, and URL user information.
pub(crate) fn redact_arguments(arguments: &[String]) -> Vec<String> {
    let mut redacted = Vec::with_capacity(arguments.len());
    let mut mask_next = false;
    for argument in arguments {
        if std::mem::take(&mut mask_next) && !argument.starts_with('-') {
            redacted.push(REDACTION.to_string());
            continue;
        }
        let argument = redact_url_credentials(argument);
        if let Some(flag) = argument
            .strip_prefix('-')
            .filter(|_| argument.starts_with('-'))
        {
            let (name, value) = match flag.split_once('=') {
                Some((name, _)) => (name, true),
                None => (flag, false),
            };
            if is_secret_flag(name.trim_start_matches('-')) {
                if value {
                    redacted.push(format!("-{name}={REDACTION}"));
                } else {
                    mask_next = true;
                    redacted.push(argument);
                }
                continue;
            }
        } else if let Some((name, _)) = argument.split_once('=') {
            if is_secret_variable(name) {
                redacted.push(format!("{name}={REDACTION}"));
                continue;
            }
        }
        redacted.push(argument);
    }
    redacted
}

fn is_secret_flag(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("auth") || SECRET_FLAG_FRAGMENTS.iter().any(|part| name.contains(part))
}

fn is_secret_variable(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        && (name.contains("PASSWORD")
            || SECRET_VARIABLE_SUFFIXES
                .iter()
                .any(|suffix| name.ends_with(suffix)))
}

/// Replaces `user:pass@` in every `scheme://` authority, wherever it appears in the text.
fn redact_url_credentials(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(index) = rest.find("://") {
        let (head, tail) = rest.split_at(index + 3);
        result.push_str(head);
        let end = tail
            .find(|character: char| {
                matches!(character, '/' | '?' | '#') || character.is_whitespace()
            })
            .unwrap_or(tail.len());
        let (authority, remainder) = tail.split_at(end);
        match authority.rfind('@') {
            Some(at) => {
                result.push_str(REDACTION);
                result.push_str(&authority[at..]);
            }
            None => result.push_str(authority),
        }
        rest = remainder;
    }
    result.push_str(rest);
    result
}

#[cfg(test)]
#[path = "stale_agent_sessions_tests.rs"]
mod tests;
