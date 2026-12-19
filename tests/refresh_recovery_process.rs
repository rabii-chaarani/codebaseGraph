use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MCP_PROTOCOL_VERSION: &str = "2025-11-25";
static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[cfg(debug_assertions)]
#[path = "support/lifecycle_faults.rs"]
mod lifecycle_faults;

fn binary() -> PathBuf {
    std::env::var_os("CARGO_BIN_EXE_codebase-graph")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_codebase-graph")))
}

fn temp_repo() -> PathBuf {
    let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after the Unix epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("cgr-{}-{sequence}-{now}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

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
                "layer": "semantic",
                "limit": 20,
                "context_limit": 0,
                "budget": 0,
                "include_structured_content": true
            }),
        )["results"]
            .as_array()
            .expect("graph_search structured results should be an array")
            .iter()
            .filter_map(|result| result["path"].as_str().map(str::to_string))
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

// Setup only: never turn an injected fault or unproven containment into a retry.
fn retryable_initial_build_failure(error: &str) -> bool {
    error.contains("failed to start guarded Ladybug phase")
        && error.contains("Resource temporarily unavailable (os error 35)")
        && error.contains("cleanup: Ok(ExitOutcome")
        && error.contains("containment_empty: true")
        && error.contains("supervision_error: None")
        && !error.contains("containment_unknown")
}

#[test]
fn initial_build_retry_requires_exact_transient_and_empty_cleanup() {
    let error="failed to start guarded Ladybug phase: Resource temporarily unavailable (os error 35); cleanup: Ok(ExitOutcome { containment_empty: true, supervision_error: None })";
    assert!(retryable_initial_build_failure(error));
    for invalid in [
        error.replace("containment_empty: true", "containment_empty: false"),
        error.replace(
            "supervision_error: None",
            "supervision_error: Some(unknown)",
        ),
        error.replace("os error 35", "os error 5"),
        error.replace("cleanup: Ok", "cleanup: Err"),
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
    matches!(health["freshness"].as_str(), Some("current" | "overdue"))
        && health["graph_readable"] == true
        && health["refresh_readiness"] == "ready"
        && health["refresh"]["pending"] == false
}

#[test]
fn recovery_wait_requires_ready_reconciliation_not_a_clock_window() {
    let ready = json!({
        "freshness": "overdue", "graph_readable": true,
        "refresh_readiness": "ready", "refresh": {"pending": false}
    });
    assert!(reconciliation_is_ready(&ready));
    let mut current = ready.clone();
    current["freshness"] = json!("current");
    assert!(reconciliation_is_ready(&current));
    for status in ["pending", "unknown"] {
        let mut blocked = ready.clone();
        blocked["freshness"] = json!(status);
        assert!(!reconciliation_is_ready(&blocked));
    }
    let mut pending = ready.clone();
    pending["refresh"]["pending"] = json!(true);
    assert!(!reconciliation_is_ready(&pending));
    let mut blocked = ready.clone();
    blocked["refresh_readiness"] = json!("blocked");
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

fn legacy_worker_pid_recovery(manual_publication: bool) {
    use fs2::FileExt;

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
            interval_ms: 100,
            spill_chunk_mib: 32,
            max_parallelism: 1,
            exclude: &[],
        },
    );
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
        let before: Value =
            serde_json::from_slice(&fs::read(storage.join("active.json")).unwrap()).unwrap();
        ManualBuild::start(&root).wait_for_success();
        let published: Value =
            serde_json::from_slice(&fs::read(storage.join("active.json")).unwrap()).unwrap();
        assert_ne!(published["generation_id"], before["generation_id"]);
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
    let previous: Value =
        serde_json::from_slice(&fs::read(storage.join("active.json")).unwrap()).unwrap();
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
    let held: Value =
        serde_json::from_slice(&fs::read(storage.join("active.json")).unwrap()).unwrap();
    assert_eq!(
        held["generation_id"], previous["generation_id"],
        "refresh bypassed writer ownership"
    );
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
    assert_ne!(recovered["active_generation"], previous["generation_id"]);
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
        assert!(
            stderr.to_ascii_lowercase().contains("restart"),
            "{role} did not report the restart requirement: {stderr}"
        );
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
