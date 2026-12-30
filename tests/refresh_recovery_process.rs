#[path = "support/phase_fixture.rs"]
mod phase_fixture;
#[path = "support/syntax_generation.rs"]
mod syntax_generation;
use syntax_generation::generation;

use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MCP_PROTOCOL_VERSION: &str = "2025-11-25";
static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[cfg(debug_assertions)]
#[path = "support/lifecycle_faults.rs"]
mod lifecycle_faults;

#[path = "support/cli_binary.rs"]
mod cli_binary;
use cli_binary::binary;

fn temp_repo() -> PathBuf {
    #[cfg(all(target_os = "linux", debug_assertions))]
    assert_eq!(
        unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) },
        0
    );
    let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after the Unix epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("cgr-{}-{sequence}-{now}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}

#[path = "support/child_guard.rs"]
mod child_guard;
use child_guard::ChildGuard;

struct ManualBuild {
    child: ChildGuard,
    stdout: PathBuf,
    stderr: PathBuf,
}

fn publication_wait_timeout() -> Duration {
    Duration::from_secs(if cfg!(windows) { 240 } else { 90 })
}

impl ManualBuild {
    fn start(root: &Path) -> Self {
        let stdout = root.join("manual-build.stdout");
        let stderr = root.join("manual-build.stderr");
        let child = ChildGuard(
            Command::new(binary())
                .current_dir(root)
                .args([
                    "build",
                    "--repo-root",
                    root.to_str().unwrap(),
                    "--mode",
                    "full",
                    "--json",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::from(fs::File::create(&stdout).unwrap()))
                .stderr(Stdio::from(fs::File::create(&stderr).unwrap()))
                .spawn()
                .unwrap(),
        );
        Self {
            child,
            stdout,
            stderr,
        }
    }

    fn poll(&mut self) -> Option<std::process::ExitStatus> {
        self.child.0.try_wait().unwrap()
    }

    fn diagnostics(&self) -> String {
        fn bounded_log(path: &Path) -> String {
            let mut text = String::new();
            if let Ok(file) = fs::File::open(path) {
                let _ = file.take(64 * 1024).read_to_string(&mut text);
            }
            text
        }
        format!(
            "stdout:\n{}\nstderr:\n{}",
            bounded_log(&self.stdout),
            bounded_log(&self.stderr)
        )
    }

    fn assert_success(&self, status: std::process::ExitStatus) {
        assert!(
            status.success(),
            "manual build failed ({status}): {}",
            self.diagnostics()
        );
    }

    fn wait_for_success(&mut self) {
        // This verifies successful publication, not a production latency bound.
        let timeout = publication_wait_timeout();
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if let Some(status) = self.poll() {
                self.assert_success(status);
                return;
            }
            thread::sleep(Duration::from_millis(25));
        }
        panic!(
            "manual build did not finish within {} seconds: {}",
            timeout.as_secs(),
            self.diagnostics()
        );
    }
}

struct McpSession {
    input: std::process::ChildStdin,
    output: BufReader<std::process::ChildStdout>,
    next_id: u64,
}
fn start_stdio(config: &Path, cwd: &Path, overrides: &[&str]) -> (ChildGuard, McpSession) {
    start_stdio_with_env(config, cwd, overrides, &[])
}
fn start_stdio_with_env(
    config: &Path,
    cwd: &Path,
    overrides: &[&str],
    environment: &[(&str, &Path)],
) -> (ChildGuard, McpSession) {
    let mut command = Command::new(binary());
    if environment
        .iter()
        .any(|(key, _)| *key == "CODEBASE_GRAPH_TEST_PHASE_BARRIER_DIR")
    {
        command.env(
            "CODEBASE_GRAPH_TEST_PHASE_EXE",
            crate::phase_fixture::path(),
        );
    }
    for (key, value) in environment {
        command.env(key, value);
    }
    let mut child = ChildGuard(
        command
            .current_dir(cwd)
            .args(["mcp", "start", "--config"])
            .arg(config)
            .args(overrides)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut session = McpSession {
        input: child.0.stdin.take().unwrap(),
        output: BufReader::new(child.0.stdout.take().unwrap()),
        next_id: 1,
    };
    let init=session.request("initialize",json!({"protocolVersion":MCP_PROTOCOL_VERSION,"capabilities":{},"clientInfo":{"name":"recovery","version":"1"}}));
    assert_eq!(init["protocolVersion"], MCP_PROTOCOL_VERSION);
    session.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    (child, session)
}
impl McpSession {
    fn send(&mut self, message: Value) {
        writeln!(self.input, "{message}").unwrap();
    }
    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], id, "{reply}");
        assert!(reply["result"].is_object(), "{reply}");
        reply["result"].clone()
    }
    fn call(&mut self, name: &str, arguments: Value) -> Value {
        let result = self.request("tools/call", json!({"name":name,"arguments":arguments}));
        assert_eq!(result["isError"], false, "{result}");
        result["structuredContent"].clone()
    }

    fn health(&mut self) -> Value {
        self.call("graph_health", json!({"include_structured_content": true}))
    }

    fn search_paths(&mut self, query: &str) -> Vec<String> {
        self.call(
            "graph_search",
            json!({
                "query": query,
                "limit": 20,
                "include_structured_content": true
            }),
        )["nodes"]
            .as_array()
            .expect("graph_search structured results should be an array")
            .iter()
            .filter_map(|result| result["id"]["path"].as_str().map(str::to_string))
            .collect()
    }
}

fn wait_for_file(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if path.is_file() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("timed out waiting for {}", path.display());
}

fn install(root: &Path) -> PathBuf {
    let output = Command::new(binary())
        .current_dir(root)
        .args([
            "install",
            "--repo-root",
            root.to_str().unwrap(),
            "--mode",
            "full",
            "--mcp-client",
            "none",
            "--instructions-target",
            "skip",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "install failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for attempt in 0..3 {
        let build = Command::new(binary())
            .current_dir(root)
            .args([
                "build",
                "--repo-root",
                root.to_str().unwrap(),
                "--mode",
                "full",
                "--json",
            ])
            .output()
            .unwrap();
        if build.status.success() {
            break;
        }
        let error = String::from_utf8_lossy(&build.stderr);
        if attempt < 2 && retryable_initial_build_failure(&error) {
            eprintln!(
                "retrying pre-injection fixture build after authenticated empty cleanup: {error}"
            );
            thread::sleep(Duration::from_millis(250));
            continue;
        }
        panic!("initial build failed: {error}");
    }
    root.join(".codebaseGraph/config.json")
}

// Only a normal worker exit after proven empty containment emits this
// diagnostic. Unknown containment and supervision failures have separate
// messages. Limit retries to pre-injection setup and this exact transient.
fn retryable_initial_build_failure(error: &str) -> bool {
    error.trim_end() == "materialization worker exited with build exited (code Some(1), signal None): Resource temporarily unavailable (os error 35)"
}

#[test]
fn initial_build_retry_requires_exact_transient_and_empty_cleanup() {
    let error = "materialization worker exited with build exited (code Some(1), signal None): Resource temporarily unavailable (os error 35)";
    assert!(retryable_initial_build_failure(error));
    for invalid in [
        error.replace(
            "build exited",
            "containment_unknown: cleanup could not be proven",
        ),
        error.replace("build exited", "supervision_error: Some(unknown)"),
        error.replace("os error 35", "os error 5"),
        error.replace("build exited", "cleanup: Err"),
        error.replace("signal None", "signal Some(9)"),
        format!("{error}; containment_empty: false"),
        format!("{error}; containment_unknown"),
    ] {
        assert!(!retryable_initial_build_failure(&invalid), "{invalid}");
    }
}

struct ConfigSettings<'a> {
    policy: &'a str,
    backend: &'a str,
    interval_ms: u64,
    spill_chunk_mib: u64,
    max_parallelism: usize,
    exclude: &'a [&'a str],
}

fn set_config(path: &Path, settings: ConfigSettings<'_>) {
    let mut config: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    config["refresh"] = json!({
        "policy": settings.policy,
        "backend": settings.backend,
        "reconcile_interval_ms": settings.interval_ms
    });
    config["materialization"]["spill_chunk_mib"] = json!(settings.spill_chunk_mib);
    config["materialization"]["max_parallelism"] = json!(settings.max_parallelism);
    config["materialization"]["exclude"] = json!(settings.exclude);
    fs::write(path, serde_json::to_vec_pretty(&config).unwrap()).unwrap();
}

fn execution_settings(health: &Value) -> &Value {
    &health["refresh"]["execution_settings"]
}

fn reconciliation_is_ready(health: &Value) -> bool {
    // An expensive native query can outlast this fixture's 100 ms interval.
    // Overdue describes reconciliation age; publication is checked by search.
    matches!(
        health["refresh_health"]["freshness"].as_str(),
        Some("current" | "overdue")
    ) && health["graph_readable"] == true
        && health["refresh_health"]["readiness"] == "ready"
        && health["refresh"]["pending"] == false
}

#[test]
fn recovery_wait_requires_ready_reconciliation_not_a_clock_window() {
    let ready = json!({
        "refresh_health": {"freshness": "overdue", "readiness":"ready"}, "graph_readable": true, "refresh": {"pending": false}
    });
    assert!(reconciliation_is_ready(&ready));
    let mut current = ready.clone();
    current["refresh_health"]["freshness"] = json!("current");
    assert!(reconciliation_is_ready(&current));
    for status in ["pending", "unknown"] {
        let mut blocked = ready.clone();
        blocked["refresh_health"]["freshness"] = json!(status);
        assert!(!reconciliation_is_ready(&blocked));
    }
    let mut pending = ready.clone();
    pending["refresh"]["pending"] = json!(true);
    assert!(!reconciliation_is_ready(&pending));
    let mut blocked = ready.clone();
    blocked["refresh_health"]["readiness"] = json!("blocked");
    assert!(!reconciliation_is_ready(&blocked));
    let mut unreadable = ready;
    unreadable["graph_readable"] = json!(false);
    assert!(!reconciliation_is_ready(&unreadable));
    assert!(!reconciliation_is_ready(&Value::Null));
}

fn wait_for_current_symbol(session: &mut McpSession, symbol: &str, path: &str) -> Value {
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut last = Value::Null;
    while Instant::now() < deadline {
        last = session.health();
        if reconciliation_is_ready(&last)
            && session
                .search_paths(symbol)
                .iter()
                .any(|entry| entry == path)
        {
            return last;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("automatic refresh did not publish {symbol}: {last}");
}

fn assert_recovered_refresh(health: &Value) {
    assert_eq!(health["refresh"]["state"], "running", "{health}");
    assert_eq!(health["refresh"]["task_alive"], true, "{health}");
    assert_eq!(health["refresh"]["pending"], false, "{health}");
    assert_eq!(health["refresh"]["last_error"], Value::Null, "{health}");
    assert_eq!(
        health["refresh"]["dirty_epoch"], health["refresh"]["reconciled_epoch"],
        "{health}"
    );
}

// Run in a separate test process so a mistaken stale-PID signal is observable
// without terminating the process which reports this regression's assertions.
#[test]
#[ignore = "subprocess fixture for legacy worker recovery"]
fn unrelated_worker_pid_fixture() {
    let Some(ready) = std::env::var_os("CODEBASE_GRAPH_UNRELATED_READY") else {
        return;
    };
    fs::write(ready, std::process::id().to_string()).unwrap();
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
}

#[test]
fn legacy_worker_pid_recovers_without_signalling_and_respects_writer_ownership() {
    legacy_worker_pid_recovery(false);
}

#[test]
fn manual_publication_does_not_prevent_later_legacy_pid_recovery() {
    legacy_worker_pid_recovery(true);
}

fn leader_repo(interval_ms: u64) -> (PathBuf, PathBuf) {
    let root = temp_repo();
    fs::write(
        root.join("initial.py"),
        "def initial_symbol():\n    return 1\n",
    )
    .unwrap();
    let config = install(&root);
    set_config(
        &config,
        ConfigSettings {
            policy: "leader",
            backend: "poll",
            interval_ms,
            spill_chunk_mib: 32,
            max_parallelism: 1,
            exclude: &[],
        },
    );
    (root, config)
}

fn legacy_worker_pid_recovery(manual_publication: bool) {
    use fs2::FileExt;

    let (root, config) = leader_repo(100);
    let ready = root.join("unrelated.ready");
    let mut unrelated = ChildGuard(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "unrelated_worker_pid_fixture",
                "--ignored",
                "--nocapture",
            ])
            .env("CODEBASE_GRAPH_UNRELATED_READY", &ready)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    wait_for_file(&ready);
    let storage = root.join(".codebaseGraph/storage");
    let state_path = storage.join("worker.json");
    let legacy_state = serde_json::to_vec(&json!({
        "version": 1,
        "build_id": "abandoned-worker",
        "worker_pid": unrelated.0.id()
    }))
    .unwrap();
    fs::write(&state_path, &legacy_state).unwrap();
    fs::write(
        root.join("latest.py"),
        "def latest_symbol():\n    return 2\n",
    )
    .unwrap();
    let (pending_symbol, pending_path) = if manual_publication {
        let before = generation(&root);
        ManualBuild::start(&root).wait_for_success();
        let published = generation(&root);
        assert_ne!(published, before);
        assert!(unrelated.0.try_wait().unwrap().is_none());
        // Reinstate the fault after publication so session recovery starts with
        // legacy state even if a manual build has already retired the record.
        fs::write(&state_path, &legacy_state).unwrap();
        // This edit precedes monitoring. Recovery must publish it without a
        // second edit or manual deletion of ownership metadata.
        fs::write(
            root.join("after_manual.py"),
            "def after_manual_symbol():\n    return 4\n",
        )
        .unwrap();
        ("after_manual_symbol", "after_manual.py")
    } else {
        ("latest_symbol", "latest.py")
    };
    let previous = generation(&root);
    let writer = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(storage.join("writer.lock"))
        .unwrap();
    writer.lock_exclusive().unwrap();
    assert!(
        fs::read(&state_path).unwrap() == legacy_state,
        "legacy PID-only state must remain present before session startup"
    );
    let (server, mut session) = start_stdio(&config, &root, &[]);

    let deadline = Instant::now() + Duration::from_secs(30);
    let mut passed_legacy_recovery = false;
    let mut last_ownership = Value::Null;
    let mut last_recovery_error = None;
    let mut next_health_poll = Instant::now();
    while Instant::now() < deadline {
        let state: Value = fs::read(&state_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(Value::Null);
        // Ownership diagnostics deliberately exclude private v2 capabilities.
        last_ownership = json!({
            "version": state["version"],
            "build_id": state["build_id"],
            "worker_pid": state["worker_pid"]
        });
        if state["version"] == 2 {
            passed_legacy_recovery = true;
            break;
        }
        assert!(
            unrelated.0.try_wait().unwrap().is_none(),
            "recovery signalled the unrelated process"
        );
        if Instant::now() >= next_health_poll {
            if let Some(error) = session.health()["refresh"]["last_error"].as_str() {
                last_recovery_error = Some(error.to_owned());
            }
            next_health_poll = Instant::now() + Duration::from_millis(250);
        }
        thread::sleep(Duration::from_millis(50));
    }
    if !passed_legacy_recovery {
        let health = session.health();
        panic!("a live unrelated PID blocked legacy metadata recovery; ownership={last_ownership}; last_recovery_error={last_recovery_error:?}; health={health}");
    }
    let held = generation(&root);
    assert_eq!(held, previous, "refresh bypassed writer ownership");
    assert!(unrelated.0.try_wait().unwrap().is_none());
    assert!(session
        .search_paths("initial_symbol")
        .iter()
        .any(|path| path == "initial.py"));
    if manual_publication {
        assert!(session
            .search_paths("latest_symbol")
            .iter()
            .any(|path| path == "latest.py"));
    }
    FileExt::unlock(&writer).unwrap();
    drop(writer);

    let recovered = wait_for_current_symbol(&mut session, pending_symbol, pending_path);
    assert_recovered_refresh(&recovered);
    assert_ne!(recovered["generation"], previous);
    assert!(unrelated.0.try_wait().unwrap().is_none());
    fs::write(
        root.join("follow_up.py"),
        "def follow_up_symbol():\n    return 3\n",
    )
    .unwrap();
    let followed = wait_for_current_symbol(&mut session, "follow_up_symbol", "follow_up.py");
    assert_recovered_refresh(&followed);
    assert!(
        unrelated.0.try_wait().unwrap().is_none(),
        "a later refresh signalled the unrelated process"
    );

    drop(session);
    drop(server);
    drop(unrelated);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn retired_internal_roles_require_restart_before_reading_requests() {
    let root = temp_repo();
    let nonexistent_request = root.join("must-not-read.json");
    let nonexistent_result = root.join("must-not-write.json");
    for role in ["materialization-worker-v1", "ladybug-write-phase-v1"] {
        let mut command = Command::new(binary());
        command
            .current_dir(&root)
            .args(["__codebase_graph_internal", role])
            .arg(&nonexistent_request);
        if role == "materialization-worker-v1" {
            command.arg(&nonexistent_result);
        }
        let output = command.output().unwrap();
        assert!(
            !output.status.success(),
            "retired role {role} unexpectedly ran"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        if role == "materialization-worker-v1" {
            assert!(stderr.to_ascii_lowercase().contains("restart"), "{stderr}");
        } else {
            assert!(stderr.contains("unknown internal command"), "{stderr}");
        }
        assert!(!nonexistent_request.exists());
        assert!(!nonexistent_result.exists());
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn legacy_memory_fields_do_not_block_refresh_of_larger_source() {
    let root = temp_repo();
    let unrelated = temp_repo();
    fs::write(
        root.join("initial.py"),
        "def initial_symbol():\n    return 1\n",
    )
    .unwrap();
    let config = install(&root);
    fs::write(
        root.join("latest.py"),
        format!(
            "# {}\ndef latest_symbol():\n    return 2\n",
            "x".repeat(4 * 1024 * 1024)
        ),
    )
    .unwrap();
    set_config(
        &config,
        ConfigSettings {
            policy: "leader",
            backend: "poll",
            interval_ms: 5_000,
            spill_chunk_mib: 1,
            max_parallelism: 1,
            exclude: &[],
        },
    );
    // Ordinary unknown-field deserialization must not resurrect retired workload ceilings.
    let mut legacy: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    legacy["materialization"]["worker_memory_mib"] = json!(2);
    legacy["materialization"]["rust_memory_mib"] = json!(1);
    fs::write(&config, serde_json::to_vec_pretty(&legacy).unwrap()).unwrap();
    let (server, mut session) = start_stdio(&config, &unrelated, &[]);
    let deadline = Instant::now() + publication_wait_timeout();
    loop {
        let health = session.health();
        let paths = session.search_paths("latest_symbol");
        if paths.iter().any(|path| path == "latest.py") {
            assert_eq!(health["graph_readable"], true);
            assert!(execution_settings(&health)
                .get("worker_memory_mib")
                .is_none());
            assert!(execution_settings(&health).get("rust_memory_mib").is_none());
            assert!(!health["refresh"]["last_error"]
                .as_str()
                .unwrap_or("")
                .contains("memory_budget_exceeded"));
            break;
        }
        assert!(
            Instant::now() < deadline,
            "retired memory options blocked refresh: {health}"
        );
        thread::sleep(Duration::from_millis(100));
    }
    drop(session);
    drop(server);
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(unrelated);
}

#[test]
fn config_hot_reload_applies_excludes_while_cli_policy_and_backend_overrides_persist() {
    let root = temp_repo();
    let unrelated = temp_repo();
    fs::write(
        root.join("tracked.py"),
        "def tracked_symbol():\n    return 1\n",
    )
    .unwrap();
    fs::write(
        root.join("ignored.py"),
        "def ignored_symbol():\n    return 2\n",
    )
    .unwrap();
    let config = install(&root);
    set_config(
        &config,
        ConfigSettings {
            policy: "off",
            backend: "native",
            interval_ms: 500,
            spill_chunk_mib: 32,
            max_parallelism: 1,
            exclude: &[],
        },
    );

    let overrides = [
        "--refresh-policy",
        "leader",
        "--refresh-backend",
        "poll",
        "--spill-chunk-mib",
        "32",
        "--max-parallelism",
        "1",
    ];
    let (server, mut session) = start_stdio(&config, &unrelated, &overrides);
    let initial_deadline = Instant::now() + Duration::from_secs(40);
    let mut initial = None;
    while Instant::now() < initial_deadline {
        let health = session.health();
        let paths = session.search_paths("ignored_symbol");
        if health["refresh"]["state"] == "running"
            && health["refresh"]["backend"] == "poll"
            && health["refresh"]["enabled"] == true
            && health["refresh"]["reconcile_interval_ms"] == 500
            && paths.iter().any(|path| path == "ignored.py")
        {
            initial = Some(health);
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    let initial = initial.expect("CLI policy/backend overrides should run the service");
    assert_eq!(execution_settings(&initial)["spill_chunk_mib"], 32);
    assert_eq!(execution_settings(&initial)["max_parallelism"], 1);

    // The config now requests the opposite policy/backend and excludes an
    // existing source file.  The explicit CLI settings must remain in force,
    // while the source-selection rule must be rebuilt from the new config.
    set_config(
        &config,
        ConfigSettings {
            policy: "off",
            backend: "native",
            interval_ms: 100,
            spill_chunk_mib: 1,
            max_parallelism: 1,
            exclude: &["ignored.py"],
        },
    );
    let deadline = Instant::now() + Duration::from_secs(40);
    let mut reloaded = None;
    while Instant::now() < deadline {
        let health = session.health();
        let paths = session.search_paths("ignored_symbol");
        let limits = execution_settings(&health);
        if health["refresh"]["state"] == "running"
            && health["refresh"]["backend"] == "poll"
            && health["refresh"]["enabled"] == true
            && health["refresh"]["reconcile_interval_ms"] == 100
            && limits["spill_chunk_mib"] == 32
            && limits["max_parallelism"] == 1
            && !paths.iter().any(|path| path == "ignored.py")
        {
            reloaded = Some(health);
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    let reloaded = reloaded.expect("config hot reload should apply excludes and interval");
    assert_eq!(reloaded["refresh"]["backend"], "poll");
    assert_eq!(reloaded["refresh"]["reconcile_interval_ms"], 100);
    assert_eq!(reloaded["refresh"]["enabled"], true);

    drop(session);
    drop(server);
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(unrelated);
}

#[path = "support/managed_refresh.rs"]
mod managed_refresh;

/// A real descendant of the supervised worker, inside its process group/job.
/// Only the child invocation has the request and barrier paths.
#[cfg(debug_assertions)]
#[test]
fn test_phase_barrier() {
    let Some((root, request, pid)) = phase_request() else {
        return;
    };
    let write_marker = |suffix: &str, value: Value| {
        let staged = root.join(format!("phase-{pid}.tmp"));
        fs::write(&staged, serde_json::to_vec(&value).unwrap()).unwrap();
        fs::rename(&staged, root.join(format!("phase-{pid}{suffix}.json"))).unwrap();
    };
    write_marker("", json!({"request_path": request, "pid":pid}));
    let deadline = Instant::now() + publication_wait_timeout();
    let allocation = root.join(format!("ALLOCATE_BYTES-{pid}"));
    let mut memory = Vec::<u8>::new();
    while !root.join("CONTINUE").is_file() {
        assert!(
            Instant::now() < deadline,
            "contained child barrier timed out"
        );
        if memory.is_empty() {
            if let Ok(size) = fs::read_to_string(&allocation) {
                if size == (8 * 1024 * 1024).to_string() {
                    memory.resize(8 * 1024 * 1024, 0x5a);
                    write_marker(".memory", json!({"pid":pid, "bytes": memory.len()}));
                }
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    std::hint::black_box(memory);
}

#[cfg(debug_assertions)]
fn phase_request() -> Option<(PathBuf, PathBuf, u32)> {
    let request = PathBuf::from(std::env::var_os("CODEBASE_GRAPH_TEST_PHASE_REQUEST")?);
    let root = std::env::var_os("CODEBASE_GRAPH_TEST_PHASE_BARRIER_DIR").unwrap();
    Some((root.into(), request, std::process::id()))
}
