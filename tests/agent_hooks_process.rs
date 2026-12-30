//! Process-level coverage for repository-local agent loop hooks.
//!
//! Exercise advisory fallback and real graph lookup without an MCP server.

use fs2::FileExt;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MANAGED_ID: &str = "codebase-graph-v1";

#[path = "support/cli_binary.rs"]
mod cli_binary;
use cli_binary::binary;

struct TempRepo {
    path: PathBuf,
}

impl TempRepo {
    fn new(label: &str) -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before Unix epoch")
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("cgh-{label}-{}-{unique}", std::process::id()));
        fs::create_dir_all(path.join(".codebaseGraph")).expect("create temporary repository");
        fs::write(
            path.join(".codebaseGraph/config.json"),
            serde_json::to_vec_pretty(&json!({
                "schema_version": 3,
                "repo_root": path,
                "repo_name": "agent-hooks-test"
            }))
            .unwrap(),
        )
        .expect("write setup config");
        Self { path }
    }

    fn config(&self) -> PathBuf {
        self.path.join(".codebaseGraph/config.json")
    }

    fn hook(&self, relative: &str) -> PathBuf {
        self.path.join(relative)
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run(repo: &TempRepo, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .current_dir(&repo.path)
        .output()
        .expect("run codebase-graph")
}

fn run_with_stdin(repo: &TempRepo, args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(binary())
        .args(args)
        .current_dir(&repo.path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn codebase-graph");
    {
        let stdin = child.stdin.as_mut().expect("runner stdin");
        std::io::Write::write_all(stdin, input).expect("write runner input");
    }
    child.wait_with_output().expect("wait for codebase-graph")
}

struct HookChild(Option<Child>);

impl HookChild {
    fn wait_with_timeout(mut self, timeout: Duration) -> Output {
        let started = Instant::now();
        loop {
            let child = self.0.as_mut().expect("hook child is present");
            if child.try_wait().expect("poll hook child").is_some() {
                return self
                    .0
                    .take()
                    .unwrap()
                    .wait_with_output()
                    .expect("collect hook output");
            }
            if started.elapsed() >= timeout {
                let mut child = self.0.take().unwrap();
                let _ = child.kill();
                let output = child
                    .wait_with_output()
                    .expect("collect timed-out hook output");
                panic!(
                    "hook process exceeded {timeout:?}: status={}, stdout={}, stderr={}",
                    output.status,
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for HookChild {
    fn drop(&mut self) {
        if let Some(child) = self.0.as_mut() {
            if child.try_wait().ok().flatten().is_none() {
                let _ = child.kill();
            }
            let _ = child.wait();
        }
    }
}

fn spawn_copilot_hook(repo: &TempRepo) -> (HookChild, ChildStdin) {
    let mut child = Command::new(binary())
        .args([
            "agent-hooks",
            "run",
            "--client",
            "github-copilot",
            "--config",
            repo.config().to_str().unwrap(),
            "--managed-id",
            MANAGED_ID,
        ])
        .current_dir(&repo.path)
        .env_remove("COPILOT_AGENT_PROMPT")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn Copilot hook process");
    let stdin = child.stdin.take().expect("Copilot hook stdin");
    (HookChild(Some(child)), stdin)
}

fn hook_payload(session_id: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "sessionId": session_id,
        "toolName": "view",
        "toolResult": {}
    }))
    .unwrap()
}

fn run_copilot_hook(repo: &TempRepo, session_id: &str, timeout: Duration) -> (Output, Duration) {
    let (child, mut stdin) = spawn_copilot_hook(repo);
    let started = Instant::now();
    stdin
        .write_all(&hook_payload(session_id))
        .expect("write native Copilot hook payload");
    drop(stdin);
    let output = child.wait_with_timeout(timeout);
    (output, started.elapsed())
}

fn run_simultaneous_copilot_hooks(
    repo: &TempRepo,
    session_id: &str,
    count: usize,
    timeout: Duration,
) -> Vec<Output> {
    let gate = Arc::new(Barrier::new(count + 1));
    let mut children = Vec::with_capacity(count);
    let mut inputs = Vec::with_capacity(count);
    for _ in 0..count {
        let (child, stdin) = spawn_copilot_hook(repo);
        children.push(child);
        inputs.push(stdin);
    }

    let payload = hook_payload(session_id);
    let writers = inputs
        .into_iter()
        .map(|mut stdin| {
            let gate = Arc::clone(&gate);
            let payload = payload.clone();
            thread::spawn(move || {
                gate.wait();
                stdin
                    .write_all(&payload)
                    .expect("release simultaneous native hook input");
            })
        })
        .collect::<Vec<_>>();
    gate.wait();
    for writer in writers {
        writer.join().expect("hook stdin writer");
    }
    children
        .into_iter()
        .map(|child| child.wait_with_timeout(timeout))
        .collect()
}

fn cache_hash(value: &str) -> String {
    Sha256::digest(value.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn seed_cached_context(repo: &TempRepo, session_id: &str, marker: &str) -> (PathBuf, Value) {
    let path = repo
        .hook(".codebaseGraph/agent-hooks/sessions")
        .join(format!("{}.json", cache_hash(session_id)));
    fs::create_dir_all(path.parent().unwrap()).expect("create cache directory");
    let value = json!({
        "format": "syntax-v6",
        "prompt_hash": cache_hash("seeded prompt"),
        "bounded_graph_result": format!("[codebaseGraph advisory]\n{marker}"),
        "delivered": false,
        "timestamp": SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before Unix epoch")
            .as_millis() as u64,
    });
    fs::write(&path, serde_json::to_vec_pretty(&value).unwrap()).expect("seed cache entry");
    (path, value)
}

#[test]
fn copilot_cached_context_claim_lock_is_process_safe() {
    const PROCESS_TIMEOUT: Duration = Duration::from_secs(10);

    let repo = TempRepo::new("claim");
    let session = "cross-process-claim-session";
    let marker = "single-process-claim-context";
    let (cache_path, original_cache) = seed_cached_context(&repo, session, marker);
    let claim_lock_path = repo.hook(".codebaseGraph/agent-hooks/sessions/.claim.lock");
    let claim_lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&claim_lock_path)
        .expect("open stable cache claim lock");
    claim_lock
        .lock_exclusive()
        .expect("hold cache claim lock in parent");

    let (blocked_output, blocked_elapsed) = run_copilot_hook(&repo, session, PROCESS_TIMEOUT);
    assert!(blocked_elapsed < Duration::from_secs(3));
    assert_eq!(json_stdout(&blocked_output), json!({}));
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&cache_path).unwrap()).unwrap(),
        original_cache,
        "a contending process must leave the cache entry unclaimed"
    );
    drop(claim_lock);

    let (first_delivery, delivery_elapsed) = run_copilot_hook(&repo, session, PROCESS_TIMEOUT);
    assert!(delivery_elapsed < Duration::from_secs(3));
    let first_delivery = json_stdout(&first_delivery);
    assert_eq!(first_delivery["advisory"], true);
    assert!(first_delivery["additionalContext"]
        .as_str()
        .unwrap()
        .contains(marker));
    assert!(claim_lock_path.exists(), "claim lock file was removed");

    let (second_delivery, _) = run_copilot_hook(&repo, session, PROCESS_TIMEOUT);
    assert_eq!(json_stdout(&second_delivery), json!({}));

    let parallel_session = "parallel-cross-process-claim-session";
    let parallel_marker = "exactly-one-parallel-delivery";
    let _ = seed_cached_context(&repo, parallel_session, parallel_marker);
    const CHILDREN: usize = 6;
    let outputs =
        run_simultaneous_copilot_hooks(&repo, parallel_session, CHILDREN, PROCESS_TIMEOUT)
            .iter()
            .map(json_stdout)
            .collect::<Vec<_>>();
    let deliveries = outputs
        .iter()
        .filter(|output| {
            output["additionalContext"]
                .as_str()
                .is_some_and(|context| context.contains(parallel_marker))
        })
        .count();
    assert_eq!(deliveries, 1, "parallel hook outputs: {outputs:?}");
    for output in &outputs {
        let delivered = output["additionalContext"]
            .as_str()
            .is_some_and(|context| context.contains(parallel_marker));
        assert!(
            delivered || output == &json!({}),
            "unexpected hook output: {output}"
        );
    }
    assert!(claim_lock_path.exists(), "claim lock file was removed");

    let (after_race, _) = run_copilot_hook(&repo, parallel_session, PROCESS_TIMEOUT);
    assert_eq!(json_stdout(&after_race), json!({}));
}

fn json_stdout(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "command failed (status={}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "expected JSON stdout ({error}): {}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

fn write_json(path: &Path, value: &Value) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create hook config directory");
    }
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).expect("write hook config");
}

fn text(path: &Path) -> String {
    fs::read_to_string(path).expect("read hook config")
}

#[test]
fn install_all_clients_preserves_foreign_hooks_and_is_idempotent() {
    let repo = TempRepo::new("merge");
    write_json(
        &repo.hook(".codex/hooks.json"),
        &json!({
            "foreignSetting": "preserved",
            "hooks": {
                "SessionStart": [{"hooks": [{"type": "command", "command": "echo foreign-codex"}]}],
                "ForeignEvent": [{"hooks": [{"type": "command", "command": "echo untouched"}]}]
            }
        }),
    );
    write_json(
        &repo.hook(".claude/settings.json"),
        &json!({
            "permissions": {"allow": ["Read"]},
            "hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": "echo foreign-claude"}]}]}
        }),
    );
    write_json(
        &repo.hook(".github/hooks/codebase-graph.json"),
        &json!({
            "version": 1,
            "foreign": true,
            "hooks": {"sessionStart": [{"hooks": [{"type": "command", "bash": "echo foreign-copilot"}]}]}
        }),
    );

    let first = run(
        &repo,
        &[
            "agent-hooks",
            "install",
            "--client",
            "all",
            "--repo-root",
            repo.path.to_str().unwrap(),
            "--config",
            repo.config().to_str().unwrap(),
            "--verify",
        ],
    );
    let first_json = json_stdout(&first);
    assert_eq!(first_json["action"], "updated");
    assert_eq!(first_json["managed_id"], MANAGED_ID);
    assert_eq!(first_json["clients"].as_array().unwrap().len(), 3);
    assert_eq!(first_json["verification"]["ok"], true);
    let installed_config: Value =
        serde_json::from_str(&fs::read_to_string(repo.config()).unwrap()).unwrap();
    assert_eq!(
        installed_config["agent_hooks"]["installed_clients"],
        json!(["claude", "codex", "github-copilot"])
    );

    let codex = text(&repo.hook(".codex/hooks.json"));
    let claude = text(&repo.hook(".claude/settings.json"));
    let copilot = text(&repo.hook(".github/hooks/codebase-graph.json"));
    assert!(codex.contains("foreign-codex"));
    assert!(codex.contains("foreignSetting"));
    assert!(codex.contains("echo untouched"));
    assert!(claude.contains("foreign-claude"));
    assert!(claude.contains("\"Read\""));
    assert!(copilot.contains("foreign-copilot"));
    assert!(copilot.contains("\"foreign\": true"));
    for rendered in [&codex, &claude, &copilot] {
        assert!(
            rendered.contains(MANAGED_ID),
            "managed marker missing: {rendered}"
        );
    }
    assert!(copilot.contains("COPILOT_AGENT_PROMPT"));
    assert!(copilot.contains("command -v"));
    assert!(copilot.contains("Get-Command"));
    let copilot_json: Value = serde_json::from_str(&copilot).unwrap();
    assert_eq!(copilot_json["version"], 1);
    assert_eq!(copilot_json["hooks"]["sessionStart"][1]["type"], "command");
    assert!(copilot_json["hooks"]["sessionStart"][1]
        .get("hooks")
        .is_none());

    let before = [codex, claude, copilot];
    let second = run(
        &repo,
        &[
            "agent-hooks",
            "install",
            "--client",
            "all",
            "--repo-root",
            repo.path.to_str().unwrap(),
            "--config",
            repo.config().to_str().unwrap(),
        ],
    );
    let second_json = json_stdout(&second);
    assert_eq!(second_json["action"], "unchanged");
    assert_eq!(text(&repo.hook(".codex/hooks.json")), before[0]);
    assert_eq!(text(&repo.hook(".claude/settings.json")), before[1]);
    assert_eq!(
        text(&repo.hook(".github/hooks/codebase-graph.json")),
        before[2]
    );

    let verify = run(
        &repo,
        &[
            "agent-hooks",
            "verify",
            "--client",
            "all",
            "--repo-root",
            repo.path.to_str().unwrap(),
            "--config",
            repo.config().to_str().unwrap(),
        ],
    );
    assert_eq!(json_stdout(&verify)["ok"], true);

    let remove = run(
        &repo,
        &[
            "agent-hooks",
            "remove",
            "--client",
            "all",
            "--repo-root",
            repo.path.to_str().unwrap(),
            "--config",
            repo.config().to_str().unwrap(),
        ],
    );
    let remove_json = json_stdout(&remove);
    assert_eq!(remove_json["action"], "removed");
    for client in remove_json["clients"].as_array().unwrap() {
        assert_eq!(client["verification"], "managed_handlers_removed");
        assert_eq!(client["restart_required"], true);
        assert_eq!(client["trust_required"], false);
        assert!(client["restart_instructions"].as_str().is_some());
    }
    assert!(text(&repo.hook(".codex/hooks.json")).contains("foreign-codex"));
    assert!(!text(&repo.hook(".codex/hooks.json")).contains(MANAGED_ID));
    assert!(text(&repo.hook(".claude/settings.json")).contains("foreign-claude"));
    assert!(!text(&repo.hook(".claude/settings.json")).contains(MANAGED_ID));
    assert!(text(&repo.hook(".github/hooks/codebase-graph.json")).contains("foreign-copilot"));
    assert!(!text(&repo.hook(".github/hooks/codebase-graph.json")).contains(MANAGED_ID));
    let removed_config: Value =
        serde_json::from_str(&fs::read_to_string(repo.config()).unwrap()).unwrap();
    assert_eq!(
        removed_config["agent_hooks"]["installed_clients"],
        json!([])
    );
}

#[test]
fn install_dry_run_reports_changes_without_creating_hook_files() {
    let repo = TempRepo::new("dry-run");
    let output = run(
        &repo,
        &[
            "agent-hooks",
            "install",
            "--client",
            "all",
            "--repo-root",
            repo.path.to_str().unwrap(),
            "--config",
            repo.config().to_str().unwrap(),
            "--dry-run",
        ],
    );
    let payload = json_stdout(&output);
    assert_eq!(payload["action"], "dry_run");
    assert_eq!(payload["clients"].as_array().unwrap().len(), 3);
    assert!(!repo.hook(".codex/hooks.json").exists());
    assert!(!repo.hook(".claude/settings.json").exists());
    assert!(!repo.hook(".github/hooks/codebase-graph.json").exists());
}

#[test]
fn verify_requires_a_managed_handler_for_every_required_event() {
    let repo = TempRepo::new("verify-per-event");
    let install = run(
        &repo,
        &[
            "agent-hooks",
            "install",
            "--client",
            "codex",
            "--repo-root",
            repo.path.to_str().unwrap(),
            "--config",
            repo.config().to_str().unwrap(),
        ],
    );
    assert_eq!(json_stdout(&install)["action"], "updated");

    let hook_path = repo.hook(".codex/hooks.json");
    let mut hooks: Value = serde_json::from_str(&text(&hook_path)).unwrap();
    let session_start = hooks["hooks"]["SessionStart"]
        .as_array_mut()
        .expect("generated SessionStart hooks");
    session_start.push(session_start[0].clone());
    hooks["hooks"]
        .as_object_mut()
        .expect("generated hooks object")
        .remove("UserPromptSubmit");
    write_json(&hook_path, &hooks);

    let verify = run(
        &repo,
        &[
            "agent-hooks",
            "verify",
            "--client",
            "codex",
            "--repo-root",
            repo.path.to_str().unwrap(),
            "--config",
            repo.config().to_str().unwrap(),
        ],
    );
    let payload = json_stdout(&verify);
    assert_eq!(payload["ok"], false);
    let client = &payload["clients"][0];
    assert_eq!(
        client["events"]
            .as_array()
            .unwrap()
            .iter()
            .find(|event| event["event"] == "SessionStart")
            .unwrap()["managed_handler_count"],
        2
    );
    let missing = client["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|event| event["event"] == "UserPromptSubmit")
        .unwrap();
    assert_eq!(missing["managed_handler_count"], 0);
    assert_eq!(missing["ok"], false);
}

#[test]
fn prompt_hook_uses_repository_graph_without_a_daemon() {
    let repo = TempRepo::new("coordinator-search");
    fs::write(
        repo.path.join("search.py"),
        "def syntax_hook_result():\n    return 1\n",
    )
    .unwrap();
    let build = run(&repo, &["build", "--repo-root", ".", "--mode", "full"]);
    assert!(build.status.success(), "{build:?}");
    let output = run_with_stdin(
        &repo,
        &[
            "agent-hooks",
            "run",
            "--client",
            "codex",
            "--config",
            repo.config().to_str().unwrap(),
            "--managed-id",
            MANAGED_ID,
        ],
        br#"{"hook_event_name":"UserPromptSubmit","session_id":"loopback","cwd":".","prompt":"syntax_hook_result"}"#,
    );
    let payload = json_stdout(&output);
    assert!(payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .contains("syntax_hook_result"));
    assert!(payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .contains("readable=true"));
}

#[test]
fn runner_fail_open_handles_malformed_oversized_and_missing_graph_inputs() {
    let repo = TempRepo::new("runner");
    let config_path = repo.config();
    let config = config_path.to_str().unwrap();

    let started = std::time::Instant::now();
    let malformed = run_with_stdin(
        &repo,
        &[
            "agent-hooks",
            "run",
            "--client",
            "codex",
            "--config",
            config,
            "--managed-id",
            MANAGED_ID,
        ],
        b"{not-json",
    );
    assert!(started.elapsed() < Duration::from_secs(3));
    let malformed_json = json_stdout(&malformed);
    assert_eq!(malformed_json["advisory"], true);
    assert!(malformed_json["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .contains("malformed hook input"));

    let oversized = vec![b'x'; 1024 * 1024 + 1];
    let oversized_output = run_with_stdin(
        &repo,
        &[
            "agent-hooks",
            "run",
            "--client",
            "claude",
            "--config",
            config,
            "--managed-id",
            MANAGED_ID,
        ],
        &oversized,
    );
    let oversized_json = json_stdout(&oversized_output);
    assert_eq!(oversized_json["advisory"], true);
    assert!(oversized_json["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .contains("1 MiB bound"));

    let missing_graph = run_with_stdin(
        &repo,
        &[
            "agent-hooks",
            "run",
            "--client",
            "codex",
            "--config",
            config,
            "--managed-id",
            MANAGED_ID,
        ],
        br#"{"hook_event_name":"UserPromptSubmit","prompt":"syntax_hook_result","session_id":"runner-test"}"#,
    );
    let missing_json = json_stdout(&missing_graph);
    assert_eq!(missing_json["advisory"], true);
    assert!(missing_json["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap()
        .contains("Graph lookup was non-blocking"));

    let copilot_native = run_with_stdin(
        &repo,
        &[
            "agent-hooks",
            "run",
            "--client",
            "github-copilot",
            "--config",
            config,
            "--managed-id",
            MANAGED_ID,
        ],
        br#"{"sessionId":"copilot-native","cwd":".","prompt":"syntax_hook_result"}"#,
    );
    let copilot_json = json_stdout(&copilot_native);
    assert_eq!(copilot_json["advisory"], true);
    assert!(copilot_json["additionalContext"]
        .as_str()
        .unwrap()
        .contains("Graph lookup was non-blocking"));
    assert!(!repo.hook(".codebaseGraph/agent-hooks/sessions").exists());
}

#[test]
fn copilot_cloud_environment_is_an_explicit_noop() {
    let repo = TempRepo::new("copilot-cloud");
    let mut command = Command::new(binary());
    command
        .args([
            "agent-hooks",
            "run",
            "--client",
            "github-copilot",
            "--config",
            repo.config().to_str().unwrap(),
            "--managed-id",
            MANAGED_ID,
        ])
        .current_dir(&repo.path)
        .env("COPILOT_AGENT_PROMPT", "cloud prompt must not be persisted");
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn copilot cloud hook");
    std::io::Write::write_all(
        child.stdin.as_mut().expect("copilot stdin"),
        br#"{"hookEventName":"userPromptSubmitted","prompt":"cloud prompt must not be persisted"}"#,
    )
    .expect("write copilot input");
    let output = child.wait_with_output().expect("wait for copilot hook");
    let payload = json_stdout(&output);
    assert_eq!(payload, json!({}));
    assert!(!repo.hook(".codebaseGraph/agent-hooks/sessions").exists());
}

#[test]
fn vscode_pre_tool_rejects_legacy_advice() {
    assert_advisory_version(
        "pre",
        json!({"hook_event_name":"PreToolUse","tool_name":"read_file","session_id":"pre"}),
    );
}

#[test]
fn native_post_tool_rejects_legacy_advice() {
    assert_advisory_version(
        "post",
        serde_json::from_slice(&hook_payload("post")).unwrap(),
    );
}

fn assert_advisory_version(session: &str, payload: Value) {
    let repo = TempRepo::new(session);
    for version in [
        None,
        Some(json!("legacy")),
        Some(json!(6)),
        Some(json!("syntax-v6")),
    ] {
        let marker = if version.as_ref().and_then(Value::as_str) == Some("syntax-v6") {
            "current syntax"
        } else {
            "call graph_change_impact"
        };
        let (path, mut cache) = seed_cached_context(&repo, session, marker);
        cache.as_object_mut().unwrap().remove("format");
        if let Some(value) = version {
            cache["format"] = value;
        }
        fs::write(path, serde_json::to_vec(&cache).unwrap()).unwrap();
        let (child, mut input) = spawn_copilot_hook(&repo);
        serde_json::to_writer(&mut input, &payload).unwrap();
        drop(input);
        let reply = json_stdout(&child.wait_with_timeout(Duration::from_secs(10)));
        if cache["format"] == "syntax-v6" {
            assert_eq!(reply["advisory"], true);
        } else {
            assert_eq!(reply, json!({}));
        }
    }
}
