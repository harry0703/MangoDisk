use std::path::PathBuf;

use super::*;

const DAY: u64 = 24 * 60 * 60 * 1_000_000;
const NOW: u64 = 100 * DAY;
const OWN_PID: u32 = 9_000;

struct Builder(ProcessRecord);

fn process(pid: u32, ppid: u32, executable: &str, args: &[&str], age_days: u64) -> Builder {
    Builder(ProcessRecord {
        pid,
        ppid,
        started_at_micros: NOW - age_days * DAY,
        owned_by_current_user: true,
        executable: Some(PathBuf::from(executable)),
        name: executable.rsplit('/').next().unwrap().to_string(),
        args: args.iter().map(ToString::to_string).collect(),
        cpu_time_ms: Some(10_000),
        resident_bytes: 1_000,
    })
}

impl Builder {
    fn other_user(mut self) -> Self {
        self.0.owned_by_current_user = false;
        self
    }
    fn unreadable_image(mut self) -> Self {
        self.0.executable = None;
        self
    }
    fn build(self) -> ProcessRecord {
        self.0
    }
}

/// A forgotten Codex session with two MCP launchers, one of them with a child.
fn forgotten_codex() -> Vec<ProcessRecord> {
    vec![
        process(1, 0, "/sbin/launchd", &["launchd"], 100)
            .other_user()
            .build(),
        process(
            100,
            1,
            "/opt/codex/bin/codex",
            &["codex", "--no-daemon"],
            20,
        )
        .build(),
        process(
            101,
            100,
            "/usr/local/bin/npm",
            &["npm", "exec", "@upstash/context7-mcp"],
            20,
        )
        .build(),
        process(102, 101, "/usr/local/bin/node", &["node", "context7"], 20).build(),
        process(
            103,
            100,
            "/opt/homebrew/bin/uv",
            &["uv", "tool", "uvx", "markitdown-mcp"],
            20,
        )
        .build(),
    ]
}

fn candidates(snapshot: &[ProcessRecord]) -> Vec<CandidateTree> {
    candidate_trees(snapshot, NOW, OWN_PID)
}

/// Copy of the candidates' own snapshot, i.e. no CPU time spent between samples.
fn idle_sessions(snapshot: &[ProcessRecord]) -> Vec<DetectedSession> {
    confirm_idle(candidates(snapshot), snapshot)
}

fn with_cpu_growth(snapshot: &[ProcessRecord], growth_ms: u64) -> Vec<ProcessRecord> {
    snapshot
        .iter()
        .cloned()
        .map(|mut record| {
            record.cpu_time_ms = record.cpu_time_ms.map(|cpu| cpu + growth_ms);
            record
        })
        .collect()
}

#[test]
fn builds_one_tree_per_agent_root_with_depths_and_totals() {
    let sessions = idle_sessions(&forgotten_codex());

    assert_eq!(sessions.len(), 1);
    let session = &sessions[0].session;
    assert_eq!(session.root_pid, 100);
    assert_eq!(session.kind, AgentRootKind::Codex);
    assert_eq!(session.child_count, 3);
    assert_eq!(session.resident_bytes, 4_000);
    assert_eq!(session.age_seconds, 20 * 24 * 60 * 60);
    assert_eq!(session.command, "codex --no-daemon");
    let depths = session
        .processes
        .iter()
        .map(|process| (process.pid, process.depth))
        .collect::<Vec<_>>();
    assert_eq!(depths, [(100, 0), (101, 1), (103, 1), (102, 2)]);
}

#[test]
fn signalling_order_puts_children_before_parents() {
    let sessions = idle_sessions(&forgotten_codex());

    let order = sessions[0]
        .leaves_first
        .iter()
        .map(|process| process.pid)
        .collect::<Vec<_>>();
    assert_eq!(order, [102, 101, 103, 100]);
}

#[test]
fn mcp_launchers_below_an_agent_belong_to_its_tree_instead_of_forming_their_own() {
    let trees = candidates(&forgotten_codex());

    assert_eq!(trees.len(), 1);
}

#[test]
fn an_orphaned_mcp_server_is_its_own_session() {
    let snapshot = vec![
        process(
            200,
            1,
            "/usr/bin/safaridriver",
            &["/usr/bin/safaridriver", "--mcp"],
            5,
        )
        .build(),
        process(201, 200, "/usr/bin/helper", &["helper"], 5).build(),
    ];

    let sessions = idle_sessions(&snapshot);

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].session.kind, AgentRootKind::McpServer);
    assert_eq!(sessions[0].session.child_count, 1);
}

#[test]
fn sessions_younger_than_the_threshold_are_fresh() {
    let mut snapshot = forgotten_codex();
    let threshold_days = STALE_SESSION_MIN_AGE.as_micros() as u64 / DAY;
    snapshot[1].started_at_micros = NOW - (threshold_days - 1) * DAY;
    assert!(idle_sessions(&snapshot).is_empty());

    snapshot[1].started_at_micros = NOW - STALE_SESSION_MIN_AGE.as_micros() as u64;
    assert_eq!(
        idle_sessions(&snapshot).len(),
        1,
        "a session exactly at the threshold is stale"
    );
}

#[test]
fn a_start_time_in_the_future_is_not_stale() {
    let mut snapshot = forgotten_codex();
    snapshot[1].started_at_micros = NOW + DAY;

    assert!(idle_sessions(&snapshot).is_empty());
}

const TERMINAL_APP: &str = "/Applications/Terminal.app/Contents/MacOS/Terminal";
const CLAUDE_APP: &str = "/Applications/Claude.app/Contents/MacOS/Claude";

/// Appends `chain` (outermost first, each `(pid, executable, argv0)`) and hangs `leaf` below it.
fn host_below(
    mut snapshot: Vec<ProcessRecord>,
    chain: &[(u32, &str, &str)],
    leaf_pid: u32,
) -> Vec<ProcessRecord> {
    let mut parent = 1;
    for (pid, executable, argv0) in chain {
        snapshot.push(process(*pid, parent, executable, &[argv0], 30).build());
        parent = *pid;
    }
    snapshot
        .iter_mut()
        .find(|record| record.pid == leaf_pid)
        .unwrap()
        .ppid = parent;
    snapshot
}

#[test]
fn an_old_idle_claude_in_a_terminal_app_is_stale() {
    let snapshot = vec![
        process(
            100,
            1,
            "/x/claude/versions/2.1.0",
            &["claude", "--remote-control"],
            20,
        )
        .build(),
        process(
            101,
            100,
            "/usr/local/bin/npm",
            &["npm", "exec", "x-mcp"],
            20,
        )
        .build(),
    ];
    let snapshot = host_below(
        snapshot,
        &[
            (50, TERMINAL_APP, "Terminal"),
            (51, "/usr/bin/login", "login"),
            (52, "/bin/zsh", "-zsh"),
        ],
        100,
    );

    let sessions = idle_sessions(&snapshot);

    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].session.kind, AgentRootKind::Claude);
}

#[test]
fn codex_under_a_tmux_server_is_stale() {
    let snapshot = host_below(
        forgotten_codex(),
        &[
            (50, "/opt/homebrew/bin/tmux", "tmux"),
            (52, "/bin/zsh", "-zsh"),
        ],
        100,
    );

    assert_eq!(idle_sessions(&snapshot).len(), 1);
}

#[test]
fn a_shell_inside_an_editor_terminal_makes_the_session_eligible() {
    let snapshot = host_below(
        forgotten_codex(),
        &[
            (
                50,
                "/Applications/Visual Studio Code.app/Contents/MacOS/Electron",
                "Code",
            ),
            (52, "/bin/bash", "bash"),
        ],
        100,
    );

    assert_eq!(idle_sessions(&snapshot).len(), 1);
}

#[test]
fn gui_hosted_mcp_servers_without_a_shell_in_between_stay_excluded() {
    let mcp = || vec![process(100, 1, "/usr/local/bin/npm", &["npm", "exec", "x-mcp"], 20).build()];
    let cases: [&[(u32, &str, &str)]; 4] = [
        // Claude.app starts MCP servers through a helper.
        &[(50, CLAUDE_APP, "Claude"), (51, "/usr/local/bin/disclaimer", "disclaimer")],
        // ChatGPT.app runs the Codex app server, which runs the MCP server.
        &[
            (50, "/Applications/ChatGPT.app/Contents/MacOS/ChatGPT", "ChatGPT"),
            (51, "/opt/codex/bin/codex", "codex"),
        ],
        // An editor extension host.
        &[
            (
                50,
                "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (Plugin).app/Contents/MacOS/Code Helper (Plugin)",
                "Code Helper (Plugin)",
            ),
            (51, "/usr/local/bin/node", "node"),
        ],
        // A shell started by the application itself is a one-shot wrapper, not a person's terminal.
        &[(50, CLAUDE_APP, "Claude"), (51, "/bin/sh", "sh")],
    ];
    for chain in cases {
        let mut snapshot = host_below(mcp(), chain, 100);
        if chain[1].2 == "sh" {
            let wrapper = snapshot.iter_mut().find(|record| record.pid == 51).unwrap();
            wrapper.args = vec!["sh".into(), "-c".into(), "npm exec x-mcp".into()];
        }
        assert!(idle_sessions(&snapshot).is_empty(), "{chain:?}");
    }
}

#[test]
fn only_the_nearest_application_decides_not_a_shell_above_it() {
    // zsh starts Claude.app, which starts the MCP server directly.
    let mut snapshot =
        vec![process(100, 1, "/usr/local/bin/npm", &["npm", "exec", "x-mcp"], 20).build()];
    snapshot = host_below(
        snapshot,
        &[(52, "/bin/zsh", "-zsh"), (50, CLAUDE_APP, "Claude")],
        100,
    );

    assert!(idle_sessions(&snapshot).is_empty());
}

#[test]
fn an_unreadable_current_user_ancestor_fails_closed() {
    let mut snapshot = forgotten_codex();
    snapshot.push(
        process(60, 1, "/bin/zsh", &["zsh"], 30)
            .unreadable_image()
            .build(),
    );
    snapshot[1].ppid = 60;

    assert!(idle_sessions(&snapshot).is_empty());
}

#[test]
fn a_system_ancestor_with_an_unreadable_image_is_fine() {
    let mut snapshot = forgotten_codex();
    snapshot.push(
        process(60, 1, "/x", &["x"], 30)
            .other_user()
            .unreadable_image()
            .build(),
    );
    snapshot[1].ppid = 60;

    assert_eq!(idle_sessions(&snapshot).len(), 1);
}

#[test]
fn gui_applications_and_their_helpers_are_never_roots_even_when_named_like_an_agent() {
    let snapshot = vec![
        process(
            300,
            1,
            "/Applications/Claude.app/Contents/MacOS/Claude",
            &["Claude"],
            30,
        )
        .build(),
        process(
            301,
            300,
            "/Applications/ChatGPT.app/Contents/Resources/node_repl",
            &["node_repl"],
            30,
        )
        .build(),
        process(
            302,
            1,
            "/Applications/Codex.app/Contents/MacOS/codex",
            &["codex"],
            30,
        )
        .build(),
    ];

    assert!(candidates(&snapshot).is_empty());
}

#[test]
fn idle_trees_stay_and_busy_trees_go() {
    let snapshot = forgotten_codex();

    assert_eq!(
        confirm_idle(candidates(&snapshot), &with_cpu_growth(&snapshot, 0)).len(),
        1
    );
    // Four processes at 200 ms each is 800 ms in total, still below one second.
    assert_eq!(
        confirm_idle(candidates(&snapshot), &with_cpu_growth(&snapshot, 200)).len(),
        1
    );
    assert!(
        confirm_idle(candidates(&snapshot), &with_cpu_growth(&snapshot, 250)).is_empty(),
        "the tree total, not each process, is compared with the limit"
    );
}

#[test]
fn a_new_child_or_an_exited_child_means_activity() {
    let snapshot = forgotten_codex();

    let mut spawned = snapshot.clone();
    spawned.push(process(110, 100, "/bin/sh", &["sh"], 0).build());
    assert!(confirm_idle(candidates(&snapshot), &spawned).is_empty());

    let exited = snapshot
        .iter()
        .filter(|record| record.pid != 102)
        .cloned()
        .collect::<Vec<_>>();
    assert!(confirm_idle(candidates(&snapshot), &exited).is_empty());
}

#[test]
fn unreadable_cpu_counters_are_not_idleness() {
    let mut snapshot = forgotten_codex();
    snapshot[3].cpu_time_ms = None;

    assert!(idle_sessions(&snapshot).is_empty());
}

#[test]
fn a_reused_root_pid_in_the_second_sample_is_not_the_same_session() {
    let snapshot = forgotten_codex();
    let mut later = snapshot.clone();
    later[1].started_at_micros += 1;

    assert!(confirm_idle(candidates(&snapshot), &later).is_empty());
}

#[test]
fn processes_that_are_not_agents_or_mcp_servers_are_ignored() {
    let snapshot = vec![
        process(
            400,
            1,
            "/usr/bin/python3",
            &["python3", "/Users/a/telegram-bridge/owner/bridge.py"],
            30,
        )
        .build(),
        process(
            401,
            1,
            "/usr/bin/python3",
            &["python3", "/Users/a/telegram-bridge/masha/bridge.py"],
            30,
        )
        .build(),
        process(402, 1, "/bin/zsh", &["-zsh"], 30).build(),
        process(403, 1, "/usr/bin/vim", &["vim", "notes.md"], 30).build(),
        process(404, 1, "/usr/bin/ssh", &["ssh", "host", "claude-notes"], 30).build(),
        process(
            405,
            1,
            "/usr/bin/tail",
            &["tail", "-f", "a", "b", "c", "mcp-server-x"],
            30,
        )
        .build(),
    ];

    assert!(candidates(&snapshot).is_empty());
}

#[test]
fn this_process_its_ancestors_and_pid_one_are_never_reported() {
    let snapshot = vec![
        process(1, 0, "/sbin/launchd", &["launchd"], 100).build(),
        // An old agent session that launched this application.
        process(100, 1, "/opt/codex/bin/codex", &["codex"], 20).build(),
        process(OWN_PID - 1, 100, "/bin/zsh", &["zsh"], 20).build(),
        process(OWN_PID, OWN_PID - 1, "/app/mangodisk", &["mangodisk"], 20).build(),
        // An agent that is the application itself.
        process(500, 1, "/opt/claude/bin/claude", &["claude"], 20).build(),
    ];
    let mut named_like_agent = snapshot.clone();
    named_like_agent[3].args = vec!["claude".into()];

    assert!(candidates(&snapshot)
        .iter()
        .all(|tree| tree.root.pid == 500));
    assert!(
        candidates(&named_like_agent)
            .iter()
            .all(|tree| tree.root.pid != OWN_PID),
        "the running application is never a candidate"
    );
    let mut pid_one = snapshot.clone();
    pid_one[0].args = vec!["claude".into()];
    assert!(candidates(&pid_one).iter().all(|tree| tree.root.pid != 1));
}

#[test]
fn processes_of_other_users_are_not_reported() {
    let mut snapshot = forgotten_codex();
    snapshot[1].owned_by_current_user = false;

    assert!(candidates(&snapshot).is_empty());
}

#[test]
fn descendants_owned_by_other_users_are_not_members() {
    let mut snapshot = forgotten_codex();
    snapshot[3].owned_by_current_user = false;

    let sessions = idle_sessions(&snapshot);

    assert_eq!(sessions[0].session.child_count, 2);
}

#[test]
fn parent_cycles_and_oversized_trees_do_not_hang_or_report() {
    let mut cyclic = forgotten_codex();
    cyclic[1].ppid = 102;
    // Both launchers are candidates of each other, so neither is the topmost owner.
    assert!(candidates(&cyclic).is_empty());

    let mut huge = vec![process(100, 1, "/opt/codex/bin/codex", &["codex"], 20).build()];
    for pid in 0..=(MAX_TREE_PROCESSES as u32) {
        huge.push(process(1_000 + pid, 100, "/bin/sleep", &["sleep"], 20).build());
    }
    assert!(candidates(&huge).is_empty());
}

#[test]
fn classifies_agent_families_by_program_or_script_name() {
    let kind = |executable: &str, args: &[&str]| {
        classify_root(&process(1, 0, executable, args, 1).build())
    };
    assert_eq!(
        kind(
            "/Users/a/.local/share/claude/versions/2.1.0",
            &["claude", "--remote-control"]
        ),
        Some(AgentRootKind::Claude)
    );
    assert_eq!(
        kind(
            "/usr/local/bin/node",
            &["node", "/lib/node_modules/@openai/codex/bin/codex.js"]
        ),
        Some(AgentRootKind::Codex)
    );
    assert_eq!(
        kind("/usr/bin/gemini", &["gemini"]),
        Some(AgentRootKind::Gemini)
    );
    assert_eq!(
        kind(
            "/opt/homebrew/bin/python3.12",
            &["python3.12", "/x/bin/aider"]
        ),
        Some(AgentRootKind::Aider)
    );
    assert_eq!(
        kind("/x/opencode", &["opencode"]),
        Some(AgentRootKind::Opencode)
    );
    assert_eq!(
        kind("/x/cursor-agent", &["cursor-agent", "--resume"]),
        Some(AgentRootKind::CursorAgent)
    );
    // A program that only mentions an agent in its data is not one.
    assert_eq!(kind("/usr/bin/grep", &["grep", "claude", "file"]), None);
    assert_eq!(
        kind("/usr/local/bin/node", &["node", "server.js", "claude"]),
        None
    );
}

#[test]
fn classifies_mcp_servers_by_package_script_or_flag() {
    let is_mcp = |executable: &str, args: &[&str]| {
        classify_root(&process(1, 0, executable, args, 1).build()) == Some(AgentRootKind::McpServer)
    };
    assert!(is_mcp(
        "/bin/npm",
        &["npm", "exec", "@modelcontextprotocol/server-github"]
    ));
    assert!(is_mcp(
        "/bin/npm",
        &["npm", "exec", "@upstash/context7-mcp@latest"]
    ));
    assert!(is_mcp(
        "/bin/npm",
        &["npm", "exec", "@wonderwhy-er/desktop-commander"]
    ));
    assert!(is_mcp("/bin/uv", &["uv", "tool", "uvx", "markitdown-mcp"]));
    assert!(is_mcp("/bin/uvx", &["uvx", "mcp-server-fetch"]));
    assert!(is_mcp(
        "/usr/bin/safaridriver",
        &["/usr/bin/safaridriver", "--mcp"]
    ));
    assert!(is_mcp(
        "/usr/bin/python3",
        &["python3", "/opt/x/mcp_servers.py"]
    ));
    assert!(is_mcp("/x/cua_node/bin/node_repl", &["node_repl"]));
    assert!(!is_mcp(
        "/usr/bin/python3",
        &["python3", "/x/mcpanalyzer.py"]
    ));
    assert!(!is_mcp(
        "/usr/bin/safaridriver",
        &["safaridriver", "-p", "0"]
    ));
}

fn redacted(arguments: &[&str]) -> String {
    redact_arguments(
        &arguments
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
    )
    .join(" ")
}

#[test]
fn secret_flag_values_are_masked_in_both_spellings() {
    assert_eq!(
        redacted(&[
            "tool",
            "--token=abc",
            "--api-key",
            "abc",
            "--apikey=x",
            "--password",
            "p",
            "--secret=s"
        ]),
        "tool --token=••• --api-key ••• --apikey=••• --password ••• --secret=•••"
    );
    assert_eq!(
        redacted(&[
            "tool",
            "--auth-header",
            "Bearer abc",
            "--authorization=Bearer abc",
            "--verbose"
        ]),
        "tool --auth-header ••• --authorization=••• --verbose"
    );
    assert_eq!(redacted(&["tool", "-token", "abc"]), "tool -token •••");
}

#[test]
fn a_flag_without_a_value_does_not_mask_the_next_flag() {
    assert_eq!(
        redacted(&["tool", "--token", "--verbose", "path"]),
        "tool --token --verbose path"
    );
}

#[test]
fn secret_looking_assignments_are_masked() {
    assert_eq!(
        redacted(&["env", "GITHUB_TOKEN=ghp_x", "OPENAI_API_KEY=k", "DB_SECRET=s", "MYSQL_PASSWORD=p", "PLAIN=1", "MODE=fast"]),
        "env GITHUB_TOKEN=••• OPENAI_API_KEY=••• DB_SECRET=••• MYSQL_PASSWORD=••• PLAIN=1 MODE=fast"
    );
}

#[test]
fn url_credentials_are_masked_wherever_they_appear() {
    assert_eq!(
        redacted(&[
            "git",
            "clone",
            "https://user:pass@example.com/repo.git",
            "--url=http://u:p@h:8080/x"
        ]),
        "git clone https://•••@example.com/repo.git --url=http://•••@h:8080/x"
    );
    assert_eq!(
        redacted(&["curl", "https://example.com/a@b"]),
        "curl https://example.com/a@b"
    );
}

#[test]
fn displayed_commands_never_contain_the_secret() {
    let snapshot = vec![process(
        100,
        1,
        "/opt/codex/bin/codex",
        &[
            "codex",
            "--token",
            "s3cr3t",
            "API_KEY=s3cr3t",
            "https://u:s3cr3t@h/",
        ],
        20,
    )
    .build()];

    let session = &idle_sessions(&snapshot)[0].session;

    assert!(!session.command.contains("s3cr3t"));
    assert!(session
        .processes
        .iter()
        .all(|process| !process.command.contains("s3cr3t")));
}

#[test]
fn long_commands_are_truncated_on_character_boundaries() {
    let long = "я".repeat(300);
    let snapshot = vec![process(
        100,
        1,
        "/opt/codex/bin/codex",
        &["codex", long.as_str()],
        20,
    )
    .build()];

    let sessions = idle_sessions(&snapshot);

    assert_eq!(
        sessions[0].session.command.chars().count(),
        MAX_ROOT_COMMAND_CHARS + 1
    );
    assert!(sessions[0].session.command.ends_with('…'));
}

#[test]
fn sessions_are_ordered_oldest_first() {
    let mut snapshot = forgotten_codex();
    snapshot.push(process(600, 1, "/x/claude", &["claude"], 40).build());

    let sessions = idle_sessions(&snapshot);

    assert_eq!(
        sessions
            .iter()
            .map(|detected| detected.session.root_pid)
            .collect::<Vec<_>>(),
        [600, 100]
    );
}

/// Read-only scan of the machine running the tests: prints what is classified and what is reported.
#[test]
#[ignore = "inspects the real process table; run with --nocapture"]
fn real_machine_scan_is_read_only_and_reports_only_stale_idle_trees() {
    let snapshot = process_tree::snapshot().unwrap();
    let by_pid = snapshot
        .iter()
        .map(|record| (record.pid, record))
        .collect::<HashMap<_, _>>();
    let now = now_micros();
    println!("processes in snapshot: {}", snapshot.len());
    for record in &snapshot {
        let Some(kind) = classify_root(record) else {
            continue;
        };
        let ancestors = ancestor_pids(record.pid, &by_pid);
        println!(
            "classified pid={} kind={kind:?} age_days={:.1} owned={} session_eligible_by_ancestors={} name={} cmd={}",
            record.pid,
            now.saturating_sub(record.started_at_micros) as f64 / DAY as f64,
            record.owned_by_current_user,
            ancestors_allow_session(&ancestors, &by_pid),
            record.name,
            display_command(record, 100)
        );
    }
    let result = StaleAgentSessionService::scan().unwrap();
    println!("reported sessions: {}", result.sessions.len());
    for session in &result.sessions {
        println!(
            "STALE root={} kind={:?} age_days={:.1} children={} rss_mib={} cmd={}",
            session.root_pid,
            session.kind,
            session.age_seconds as f64 / 86_400.0,
            session.child_count,
            session.resident_bytes / 1_048_576,
            session.command
        );
        for process in &session.processes {
            println!("    {} {} {}", process.pid, process.name, process.command);
        }
    }
}
