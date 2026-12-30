use super::*;
use std::io::Cursor;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_root(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("codebase-graph-{label}-{nonce}"))
}

struct TempRootGuard(PathBuf);

impl TempRootGuard {
    fn new(label: &str) -> Self {
        let path = temp_root(label);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempRootGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn auto_selection_maps_supported_clients_and_ignores_other_mcp_targets() {
    assert_eq!(
        resolve_agent_hook_clients("auto", "codex").unwrap(),
        vec![AgentHookClient::Codex]
    );
    assert_eq!(
        resolve_agent_hook_clients("auto", "claude-project").unwrap(),
        vec![AgentHookClient::Claude]
    );
    assert_eq!(
        resolve_agent_hook_clients("auto", "generic").unwrap(),
        Vec::new()
    );
    assert_eq!(resolve_agent_hook_clients("all", "none").unwrap().len(), 3);
    assert!(resolve_agent_hook_clients("wat", "codex").is_err());
}

#[test]
fn input_bounds_are_utf8_safe_and_malformed_input_fails_open() {
    assert_eq!(truncate_chars("ééé", 2), "éé");
    assert_eq!(truncate_utf8_bytes("ééé", 5), "éé");
    assert!(prompt_from_input(&json!({"prompt": "é".repeat(4096)})).len() <= 4096);
    let bounded = hook_output(
        AgentHookClient::Codex,
        HookEvent::SessionStart,
        "x".repeat(MAX_CONTEXT_CHARS),
    );
    assert!(
        bounded["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .chars()
            .count()
            <= MAX_CONTEXT_CHARS
    );
    let mut input = Cursor::new(vec![b'x'; MAX_STDIN_BYTES + 1]);
    assert!(read_bounded_stdin(&mut input).is_err());
    let result = run_agent_hook_json(
        AgentHookClient::Codex,
        Path::new("/missing/config.json"),
        "not-json",
    );
    assert_eq!(result["advisory"], true);
}

#[test]
fn copilot_native_payloads_infer_events_without_an_event_name() {
    assert_eq!(
        event_from_input(&json!({"sessionId": "s", "cwd": "/tmp", "prompt": "find graph"})),
        HookEvent::UserPromptSubmit
    );
    assert_eq!(
        event_from_input(&json!({"sessionId": "s", "toolName": "view", "toolArgs": {}})),
        HookEvent::PreToolUse
    );
    assert_eq!(
        event_from_input(&json!({"sessionId": "s", "toolName": "view", "toolResult": {}})),
        HookEvent::PostToolUse
    );
    assert_eq!(
        event_from_input(&json!({"sessionId": "s", "source": "new"})),
        HookEvent::SessionStart
    );
}

#[test]
fn copilot_cache_hashes_prompts_and_delivers_once() {
    let root = temp_root("hook-cache");
    fs::create_dir_all(&root).unwrap();
    write_cache(
        &root,
        "session",
        "private prompt text",
        "bounded graph context",
    );
    let path = cache_dir(&root).join(format!("{}.json", hash_id("session")));
    let stored = fs::read_to_string(&path).unwrap();
    assert!(!stored.contains("private prompt text"));
    let delivered = take_cached_context(&root, "session").unwrap();
    assert!(delivered.starts_with("[codebaseGraph advisory]\n"));
    assert!(delivered.contains("bounded graph context"));
    assert!(take_cached_context(&root, "session").is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn copilot_cache_claim_is_atomic_across_concurrent_tool_hooks() {
    let root = std::sync::Arc::new(temp_root("hook-cache-race"));
    fs::create_dir_all(root.as_ref()).unwrap();
    write_cache(root.as_ref(), "shared-session", "prompt", "graph context");
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
    let threads = (0..8)
        .map(|_| {
            let root = std::sync::Arc::clone(&root);
            let barrier = std::sync::Arc::clone(&barrier);
            std::thread::spawn(move || {
                barrier.wait();
                take_cached_context(root.as_ref(), "shared-session")
            })
        })
        .collect::<Vec<_>>();
    let delivered = threads
        .into_iter()
        .filter_map(|thread| thread.join().unwrap())
        .count();
    assert_eq!(delivered, 1);
    fs::remove_dir_all(root.as_ref()).unwrap();
}

#[test]
fn copilot_cache_claim_skips_a_busy_lock_without_consuming_the_cache() {
    let root = TempRootGuard::new("hook-cache-busy-lock");
    write_cache(root.path(), "session", "prompt", "graph context");

    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(cache_dir(root.path()).join(CACHE_CLAIM_LOCK_NAME))
        .unwrap();
    lock.try_lock_exclusive().unwrap();

    let cache_path = cache_dir(root.path()).join(format!("{}.json", hash_id("session")));
    let worker_root = root.path().to_path_buf();
    let (sender, receiver) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let result = take_cached_context(&worker_root, "session");
        let _ = sender.send(());
        result
    });
    let completed_while_locked = receiver.recv_timeout(HOOK_DEADLINE).is_ok();
    drop(lock);
    let result = worker.join();
    let cache_remains = cache_path.exists();

    assert!(
        completed_while_locked,
        "busy lock acquisition should not wait"
    );
    assert!(result.is_ok(), "cache consumer thread should complete");
    assert!(result.unwrap().is_none());
    assert!(cache_remains, "busy lock must leave the cache entry intact");
    assert_eq!(
        take_cached_context(root.path(), "session").as_deref(),
        Some("[codebaseGraph advisory]\ngraph context")
    );
    assert!(take_cached_context(root.path(), "session").is_none());
}

#[test]
fn copilot_cache_claim_lock_is_stable_and_survives_purge() {
    let root = TempRootGuard::new("hook-cache-lock-lifetime");
    for (session, context) in [("first", "first context"), ("second", "second context")] {
        write_cache(root.path(), session, "prompt", context);
        assert!(take_cached_context(root.path(), session).is_some());
    }

    let lock_path = cache_dir(root.path()).join(CACHE_CLAIM_LOCK_NAME);
    assert!(lock_path.is_file());
    let lock_count = fs::read_dir(cache_dir(root.path()))
        .unwrap()
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".lock"))
        .count();
    assert_eq!(lock_count, 1);

    let sentinel = br#"{"timestamp":0,"sentinel":"keep lock bytes"}"#;
    fs::write(&lock_path, sentinel).unwrap();
    purge_cache(root.path());
    assert_eq!(fs::read(&lock_path).unwrap(), sentinel);

    write_cache(root.path(), "third", "prompt", "third context");
    assert!(take_cached_context(root.path(), "third").is_some());
    assert_eq!(fs::read(&lock_path).unwrap(), sentinel);
    assert!(lock_path.is_file());
}

#[test]
fn copilot_cache_claim_fails_open_when_lock_cannot_be_opened() {
    let root = TempRootGuard::new("hook-cache-invalid-lock");
    write_cache(root.path(), "session", "prompt", "graph context");
    let lock_path = cache_dir(root.path()).join(CACHE_CLAIM_LOCK_NAME);
    fs::create_dir(&lock_path).unwrap();

    let cache_path = cache_dir(root.path()).join(format!("{}.json", hash_id("session")));
    assert!(take_cached_context(root.path(), "session").is_none());
    assert!(cache_path.exists());
}

#[test]
fn missing_freshness_is_explicitly_advisory() {
    assert!(freshness_advisory(&json!({"structuredContent": {}}))
        .unwrap()
        .contains("unknown"));
}

#[test]
fn hook_target_paths_are_repository_local() {
    let root = Path::new("/tmp/repository");
    assert_eq!(
        hook_target_path(root, AgentHookClient::Codex),
        PathBuf::from("/tmp/repository/.codex/hooks.json")
    );
    assert_eq!(
        hook_target_path(root, AgentHookClient::GithubCopilot),
        PathBuf::from("/tmp/repository/.github/hooks/codebase-graph.json")
    );
}

#[test]
fn merge_preserves_foreign_handlers_and_is_idempotent() {
    let config_path = Path::new("/tmp/repository/.codebaseGraph/config.json");
    let existing = json!({
        "foreign": true,
        "hooks": {
            "SessionStart": [{
                "hooks": [{
                    "type": "command",
                    "command": "scryer hook"
                }]
            }]
        }
    });
    let (first, _) = merge_hooks(
        AgentHookClient::Codex,
        existing,
        config_path,
        "/usr/local/bin/codebase-graph",
    )
    .unwrap();
    let (second, _) = merge_hooks(
        AgentHookClient::Codex,
        first.clone(),
        config_path,
        "/usr/local/bin/codebase-graph",
    )
    .unwrap();
    assert_eq!(first, second);
    assert_eq!(first["foreign"], true);
    assert_eq!(
        first["hooks"]["SessionStart"][0]["hooks"][0]["command"],
        "scryer hook"
    );
    assert!(serde_json::to_string(&first).unwrap().contains(MANAGED_ID));

    let (claude, _) = merge_hooks(
        AgentHookClient::Claude,
        json!({}),
        config_path,
        "C:\\Program Files\\codebase-graph.exe",
    )
    .unwrap();
    let handler = &claude["hooks"]["SessionStart"][0]["hooks"][0];
    assert_eq!(handler["command"], "C:\\Program Files\\codebase-graph.exe");
    assert!(handler["args"]
        .as_array()
        .unwrap()
        .iter()
        .any(|value| value == MANAGED_ID));
}

#[test]
fn multi_client_reconciliation_preflights_every_file_before_writing() {
    let root = temp_root("hook-transaction");
    fs::create_dir_all(root.join(".codebaseGraph")).unwrap();
    let config = root.join(".codebaseGraph/config.json");
    write_json(
        &config,
        &json!({"schema_version": 3, "repo_root": root.clone()}),
    )
    .unwrap();
    let codex = hook_target_path(&root, AgentHookClient::Codex);
    write_json(&codex, &json!({"hooks": {}, "foreign": true})).unwrap();
    let before = fs::read(&codex).unwrap();
    let claude = hook_target_path(&root, AgentHookClient::Claude);
    fs::create_dir_all(claude.parent().unwrap()).unwrap();
    fs::write(&claude, b"{").unwrap();

    let error = reconcile_agent_hooks_with_command(
        &root,
        &config,
        "/usr/local/bin/codebase-graph",
        &[AgentHookClient::Codex, AgentHookClient::Claude],
        false,
    )
    .unwrap_err();
    assert!(error.contains("failed to parse agent hook config"));
    assert_eq!(fs::read(&codex).unwrap(), before);
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn automatic_clients_ignore_unknown_adapters() {
    assert!(selection::resolve_agent_hook_clients("auto", "unknown")
        .unwrap()
        .is_empty());
    assert!(selection::resolve_agent_hook_clients("unknown", "codex").is_err());
}
#[test]
fn managed_markers_require_adjacent_arguments() {
    assert!(!managed::managed_command(
        &json!({"args":["--managed-id","foreign",MANAGED_ID]})
    ));
    assert!(managed::managed_command(
        &json!({"args":["--managed-id",MANAGED_ID]})
    ));
}
#[test]
fn ownership_is_sorted_and_preserves_other_clients() {
    let hooks = json!({"installed_clients":["other","other","claude"]});
    assert_eq!(
        ownership::updated_clients(&hooks, &[AgentHookClient::Claude], false),
        ["other"]
    );
    assert_eq!(
        ownership::updated_clients(&hooks, &[AgentHookClient::Codex], true),
        ["claude", "codex", "other"]
    );
}
#[test]
fn planning_leaves_missing_files_absent_and_reports_dry_run() {
    let root = temp_root("plan");
    let plan =
        planning::install(&root, AgentHookClient::Claude, Path::new("config"), "cbg").unwrap();
    assert!(!plan.path.exists());
    assert_eq!(summary::report(vec![plan], true, true)["action"], "dry_run");
}

#[test]
fn failed_ownership_update_restores_modified_files_and_removes_new_files() {
    let root = TempRootGuard::new("ownership-rollback");
    let config = root.path().join("setup.json");
    let original = br#"{"agent_hooks":false}"#;
    fs::write(&config, original).unwrap();
    let clients = [AgentHookClient::Claude, AgentHookClient::Codex];
    let existing = hook_target_path(root.path(), clients[0]);
    fs::create_dir_all(existing.parent().unwrap()).unwrap();
    let bytes = br#"{ "other": 42 }"#;
    fs::write(&existing, bytes).unwrap();
    let plan =
        clients.map(|client| planning::install(root.path(), client, &config, "cbg").unwrap());
    let error = transaction::apply(&plan, &config, Some(original), &clients, true).unwrap_err();
    assert!(error.contains("agent_hooks must be an object"), "{error}");
    assert_eq!(fs::read(existing).unwrap(), bytes);
    assert_eq!(fs::read(config).unwrap(), original);
    assert!(!plan[1].path.exists());
}
#[test]
fn missing_events_report_every_expected_handler() {
    let reports = verify::events(AgentHookClient::Claude, None);
    assert_eq!(reports.len(), 4);
    assert!(reports
        .iter()
        .all(|r| r["ok"] == false && r["managed_handler_count"] == 0));
}
#[test]
fn explicit_events_take_precedence_over_prompt_shape() {
    assert_eq!(
        event::event_from_input(&json!({"hook_event_name":"post-tool-use","prompt":"hello"})),
        HookEvent::PostToolUse
    );
    assert_eq!(
        event::event_from_input(&json!({"toolName":"read","toolResult":null})),
        HookEvent::PostToolUse
    );
}
#[test]
fn cached_context_is_advisory_and_delivered_once() {
    let root = TempRootGuard::new("bounded-delivery");
    cache::write_cache(root.path(), "session", "prompt", "context");
    let delivered = claim::take_cached_context(root.path(), "session").unwrap();
    let direct = output::hook_output(
        AgentHookClient::GithubCopilot,
        HookEvent::UserPromptSubmit,
        "context".into(),
    );
    assert_eq!(direct["additionalContext"], delivered);
    assert!(claim::take_cached_context(root.path(), "session").is_none());
}
#[test]
fn hook_working_directories_must_be_inside_the_repository() {
    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    assert!(workspace::validate_cwd(&json!({}), &root).is_ok());
    let other = root.parent().unwrap();
    assert!(workspace::validate_cwd(&json!({"cwd":other}), &root)
        .unwrap_err()
        .contains("does not belong"));
}
#[test]
fn native_pre_tool_does_not_consume_the_post_tool_advisory() {
    let guard = TempRootGuard::new("native-post");
    let root = guard.path();
    write_cache(root, "s", "p", "cached");
    let input = json!({"sessionId":"s","toolName":"read"});
    assert_eq!(
        delivery::cached(HookEvent::PreToolUse, &input, Some(root)),
        json!({})
    );
    assert_eq!(
        delivery::cached(HookEvent::PostToolUse, &input, Some(root))["advisory"],
        true
    );
}

#[test]
fn stale_syntax_sources_trigger_a_freshness_advisory() {
    let stale = json!({"freshness":"stale_or_unavailable"});
    assert!(freshness_advisory(&stale)
        .unwrap()
        .contains("stale_or_unavailable"));
    assert!(freshness_advisory(&json!({"freshness":"indexed_sources_match"})).is_none());
}
