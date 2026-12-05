use super::{
    batch::WatchChangeBatch,
    config::{RefreshConfigOverrides, RefreshServiceConfig},
    destination::{refresh_lock_path, resolve_refresh_runtime},
    execution::RefreshExecutionPlan,
    filter::WatchEventFilter,
    native::message::WatchMessage,
    native_batch_tests::apply_watch_message,
    owner::{start_refresh_service, INJECT_REFRESH_SPAWN_FAILURE},
    poll::run_poll_watch_until,
    retry::{execute_refresh_with_policy, RefreshObserver, RefreshRetryPolicy},
    schedule::WatchLoopHooks,
    snapshot::watch_file_snapshot,
    state::{clock::unix_ms, RefreshCancellation, RefreshState},
    status::RefreshStatusMetrics,
};
use crate::{
    api::{
        context::{resolve_runtime, GraphRefreshBackend, GraphRefreshPolicy},
        contracts::{RefreshLoopConfig, RepoSelector},
        materialization::MaterializeOptions,
    },
    protocol::NativeSyntaxMaterializationResponse,
};
use notify::{Event, EventKind};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Instant,
};

use crate::protocol::ManifestDiff;
use crate::storage::layout::direct::DirectLayout;
use crate::storage::locks::{try_open_locked, LockMode};
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn unique_temp_dir(prefix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    ))
}

fn skipped_response() -> NativeSyntaxMaterializationResponse {
    NativeSyntaxMaterializationResponse::skipped(
        BTreeMap::new(),
        ManifestDiff {
            added: Vec::new(),
            modified: Vec::new(),
            unchanged: Vec::new(),
            deleted: Vec::new(),
            force_rebuild: false,
        },
        Vec::new(),
        Vec::new(),
        BTreeMap::new(),
    )
}

#[test]
fn refresh_status_reports_configured_limits_and_worker_placeholders() {
    let state = RefreshState::with_config(RefreshServiceConfig {
        policy: GraphRefreshPolicy::Leader,
        include_fts: false,
        spill_chunk_mib: 16,
        max_parallelism: 1,
        backend: GraphRefreshBackend::Auto,
        reconcile_interval: Duration::from_secs(30),
        explicit_overrides: RefreshConfigOverrides::default(),
    });

    let status = state.as_json();
    assert_eq!(status["worker_pid"], serde_json::Value::Null);
    assert_eq!(status["execution_settings"]["spill_chunk_mib"], 16);
    assert_eq!(status["execution_settings"]["max_parallelism"], 1);
    assert_eq!(status["phase_high_water_marks"], serde_json::json!({}));
    assert_eq!(status["spill_bytes"], 0);
    assert_eq!(status["task_alive"], true);
    assert_eq!(status["state"], "starting");
    assert_eq!(status["effective_root"], serde_json::Value::Null);
    assert_eq!(
        status["last_successful_reconciliation_unix_ms"],
        serde_json::Value::Null
    );
    assert_eq!(status["oldest_pending_unix_ms"], serde_json::Value::Null);
    assert_eq!(status["next_retry_unix_ms"], serde_json::Value::Null);
    assert_eq!(status["reconcile_interval_ms"], 30_000);
    assert_eq!(status["dirty_epoch"], 0);
    assert_eq!(status["reconciled_epoch"], 0);
}

#[test]
fn refresh_status_acknowledges_only_the_epoch_captured_by_a_refresh() {
    let state = RefreshState::with_config(RefreshServiceConfig::default());
    let first_epoch = state.mark_dirty_at(100);
    state.mark_refreshing("test");
    let second_epoch = state.mark_dirty_at(200);
    assert_eq!((first_epoch, second_epoch), (1, 2));

    let response = skipped_response();
    state.mark_refreshed(RefreshStatusMetrics {
        backend: "test",
        event_count: 1,
        changed_paths: 1,
        rebuilt: 0,
        deleted: 0,
        database_written: response.database_written,
        overflow_count: 0,
        filtered_event_count: 0,
        phase_high_water_marks: &response.phase_high_water_marks,
        spill_bytes: response.spill_bytes,
    });

    let status = state.snapshot();
    assert_eq!(status.dirty_epoch, 2);
    assert_eq!(status.reconciled_epoch, 1);
    assert!(status.pending);
    assert_eq!(status.oldest_pending_unix_ms, Some(100));
    assert!(status.last_successful_reconciliation_unix_ms.is_some());

    state.acknowledge_reconciliation(2);
    let status = state.snapshot();
    assert_eq!(status.reconciled_epoch, 2);
    assert!(!status.pending);
    assert_eq!(status.oldest_pending_unix_ms, None);
}

#[test]
fn terminal_refresh_status_drops_leadership_and_keeps_work_pending() {
    let state = RefreshState::with_config(RefreshServiceConfig::default());
    state.mark_leader();
    state.mark_dirty_at(123);
    state.set_error("failed", "refresh task exited".to_string());

    let status = state.snapshot();
    assert!(!status.task_alive);
    assert_eq!(status.state, "stopped");
    assert_eq!(status.role, "stopped");
    assert_eq!(status.leader_pid, None);
    assert_eq!(status.worker_pid, None);
    assert!(status.pending);
    assert_eq!(status.oldest_pending_unix_ms, Some(123));
}

#[test]
fn watch_filter_never_admits_configured_storage_root() {
    let root = unique_temp_dir("codebase-graph-rust-watch-filter-storage");
    let storage_root = root.join("graph-storage");
    fs::create_dir_all(&storage_root).unwrap();
    let options = MaterializeOptions {
        source_root: Some(root.clone()),
        storage_root: Some(storage_root.clone()),
        include_patterns: vec!["graph-storage/*".to_string()],
        ..MaterializeOptions::default()
    };
    let filter = WatchEventFilter::from_options(&root, &options).unwrap();

    assert_eq!(
        filter.relevant_path(&storage_root.join("generated.rs")),
        None
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn poll_snapshot_keeps_default_config_trigger_outside_protected_source_selection() {
    let root = unique_temp_dir("codebase-graph-refresh-config-trigger");
    let state_dir = root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).unwrap();
    fs::write(state_dir.join("config.json"), "{}\n").unwrap();
    fs::write(root.join("main.py"), "print('ok')\n").unwrap();
    let filter = WatchEventFilter::from_options(
        &root,
        &MaterializeOptions {
            source_root: Some(root.clone()),
            ..MaterializeOptions::default()
        },
    )
    .unwrap();

    let snapshot = watch_file_snapshot(&filter).unwrap();
    assert!(snapshot.contains_key(".codebaseGraph/config.json"));
    assert!(snapshot.contains_key("main.py"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn pathless_rescan_event_forces_a_full_refresh_batch() {
    let root = unique_temp_dir("codebase-graph-refresh-pathless-rescan");
    fs::create_dir_all(&root).unwrap();
    let filter = WatchEventFilter::from_options(
        &root,
        &MaterializeOptions {
            source_root: Some(root.clone()),
            ..MaterializeOptions::default()
        },
    )
    .unwrap();
    let mut batch = WatchChangeBatch::default();
    let event = Event::new(EventKind::Other).set_flag(notify::event::Flag::Rescan);
    apply_watch_message(WatchMessage::Event(event), &filter, &mut batch).unwrap();
    assert!(batch.full_rescan);
    assert_eq!(batch.event_count, 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn configuration_change_restarts_before_a_failed_refresh_attempt() {
    let root = unique_temp_dir("codebase-graph-refresh-config-restart");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("main.py"), "print('ok')\n").unwrap();
    let options = MaterializeOptions {
        source_root: Some(root.clone()),
        ..MaterializeOptions::default()
    };
    let filter = WatchEventFilter::from_options(&root, &options).unwrap();
    let config_path = root.join(".codebaseGraph").join("config.json");
    fs::create_dir_all(config_path.parent().unwrap()).unwrap();
    fs::write(&config_path, "{}\n").unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_in_refresh = Arc::clone(&calls);
    let mut refresh = move |_batch: &WatchChangeBatch| {
        calls_in_refresh.fetch_add(1, Ordering::SeqCst);
        Ok(true)
    };
    let before = |_batch: &WatchChangeBatch| {};
    let retry_delay = || Duration::from_secs(1);
    let hooks = WatchLoopHooks {
        should_stop: &|| false,
        restart_on_config: true,
        before_refresh: &before,
        retry_delay: &retry_delay,
    };
    let result = run_poll_watch_until(
        RefreshLoopConfig {
            poll_interval: Duration::from_millis(1),
            debounce: Duration::from_millis(0),
            max_wait: Duration::from_millis(2),
            max_iterations: Some(1),
        },
        &filter,
        Some(Duration::from_millis(1)),
        hooks,
        &mut refresh,
    );
    assert!(result
        .unwrap_err()
        .contains("configuration changed; rebuilding watcher"));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn configuration_fingerprint_detects_same_size_replacement() {
    let root = unique_temp_dir("codebase-graph-refresh-config-fingerprint");
    let state_dir = root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).unwrap();
    let config_path = state_dir.join("config.json");
    fs::write(&config_path, "{\"include\":[\"src/**\"]}\n").unwrap();
    let filter = WatchEventFilter::from_options(
        &root,
        &MaterializeOptions {
            source_root: Some(root.clone()),
            ..MaterializeOptions::default()
        },
    )
    .unwrap();
    assert!(!filter.configuration.configuration_changed());
    let original_metadata = fs::metadata(&config_path).unwrap();
    let original_modified = original_metadata.modified().unwrap();
    let original_len = original_metadata.len();
    fs::write(&config_path, "{\"include\":[\"lib/**\"]}\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&config_path)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(original_modified))
        .unwrap();
    let replaced_metadata = fs::metadata(&config_path).unwrap();
    assert_eq!(replaced_metadata.len(), original_len);
    assert_eq!(replaced_metadata.modified().unwrap(), original_modified);
    assert!(filter.configuration.configuration_changed());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn blocked_retry_deadline_grows_and_is_reported() {
    let state = RefreshState::with_config(RefreshServiceConfig::default());
    state.mark_refresh_error("poll", 1, 1, "permission denied".to_string(), false);
    let first = state
        .snapshot()
        .next_retry_unix_ms
        .expect("blocked work should schedule a retry");
    state.mark_refresh_error("poll", 1, 1, "permission denied".to_string(), false);
    let second = state
        .snapshot()
        .next_retry_unix_ms
        .expect("repeated blocked work should retain a retry");
    assert!(second >= first.saturating_add(4_000));
}

#[test]
fn scheduler_waits_for_the_announced_blocked_retry_deadline() {
    let root = unique_temp_dir("codebase-graph-refresh-blocked-schedule");
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.py");
    fs::write(&source, "print(0)\n").unwrap();
    let filter = WatchEventFilter::from_options(
        &root,
        &MaterializeOptions {
            source_root: Some(root.clone()),
            ..MaterializeOptions::default()
        },
    )
    .unwrap();
    let writer = thread::spawn({
        let source = source.clone();
        move || {
            thread::sleep(Duration::from_millis(2));
            fs::write(source, "print(1)\n").unwrap();
        }
    });
    let state = Arc::new(RefreshState::with_config(RefreshServiceConfig::default()));
    let attempts = Arc::new(Mutex::new(Vec::new()));
    let observed_attempts = Arc::clone(&attempts);
    let state_for_refresh = Arc::clone(&state);
    let retry_delay = || {
        state
            .snapshot()
            .next_retry_unix_ms
            .and_then(|deadline| deadline.checked_sub(unix_ms()))
            .map(|millis| Duration::from_millis(millis as u64))
            .unwrap_or_else(|| Duration::from_secs(1))
    };
    let mut refresh = move |_batch: &WatchChangeBatch| {
        let mut attempts = observed_attempts.lock().unwrap();
        attempts.push(Instant::now());
        if attempts.len() == 1 {
            state_for_refresh.mark_blocked_until(unix_ms().saturating_add(20));
            Ok(false)
        } else {
            Ok(true)
        }
    };
    let before = |_batch: &WatchChangeBatch| {};
    let hooks = WatchLoopHooks {
        should_stop: &|| false,
        restart_on_config: false,
        before_refresh: &before,
        retry_delay: &retry_delay,
    };
    run_poll_watch_until(
        RefreshLoopConfig {
            poll_interval: Duration::from_millis(1),
            debounce: Duration::from_millis(0),
            max_wait: Duration::from_millis(2),
            max_iterations: Some(1),
        },
        &filter,
        Some(Duration::from_secs(60)),
        hooks,
        &mut refresh,
    )
    .unwrap();
    writer.join().unwrap();
    let attempts = attempts.lock().unwrap();
    assert_eq!(attempts.len(), 2);
    assert!(attempts[1].duration_since(attempts[0]) >= Duration::from_millis(15));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sustained_path_events_still_force_a_due_full_reconciliation() {
    let root = unique_temp_dir("codebase-graph-refresh-periodic-full");
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.py");
    fs::write(&source, "print(0)\n").unwrap();
    let filter = WatchEventFilter::from_options(
        &root,
        &MaterializeOptions {
            source_root: Some(root.clone()),
            ..MaterializeOptions::default()
        },
    )
    .unwrap();
    let writer = thread::spawn({
        let source = source.clone();
        move || {
            for index in 1..=40 {
                let _ = fs::write(&source, format!("print({index})\n"));
                thread::sleep(Duration::from_millis(1));
            }
        }
    });
    let full_passes = Arc::new(AtomicUsize::new(0));
    let observed_full_passes = Arc::clone(&full_passes);
    let before = |_batch: &WatchChangeBatch| {};
    let retry_delay = || Duration::from_secs(1);
    let hooks = WatchLoopHooks {
        should_stop: &|| false,
        restart_on_config: false,
        before_refresh: &before,
        retry_delay: &retry_delay,
    };
    let mut refresh = move |batch: &WatchChangeBatch| {
        if batch.full_rescan {
            observed_full_passes.fetch_add(1, Ordering::SeqCst);
        }
        Ok(true)
    };
    let result = run_poll_watch_until(
        RefreshLoopConfig {
            poll_interval: Duration::from_millis(1),
            debounce: Duration::from_millis(0),
            max_wait: Duration::from_millis(2),
            max_iterations: Some(2),
        },
        &filter,
        Some(Duration::from_millis(2)),
        hooks,
        &mut refresh,
    );
    writer.join().unwrap();
    result.unwrap();
    assert!(full_passes.load(Ordering::SeqCst) >= 1);
    let _ = fs::remove_dir_all(root);
}

struct RecordingObserver {
    retries: Vec<(bool, String, usize, usize)>,
    successes: Vec<(usize, usize, usize)>,
}

impl RecordingObserver {
    fn new() -> Self {
        Self {
            retries: Vec::new(),
            successes: Vec::new(),
        }
    }
}

impl RefreshObserver for RecordingObserver {
    fn on_success(
        &mut self,
        response: &NativeSyntaxMaterializationResponse,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String> {
        self.successes.push((
            event_count,
            changed_paths,
            response.diff.rebuild_paths().len(),
        ));
        Ok(())
    }

    fn on_error(
        &mut self,
        error: &str,
        retrying: bool,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String> {
        self.retries
            .push((retrying, error.to_string(), event_count, changed_paths));
        Ok(())
    }
}

#[test]
fn refresh_retry_policy_retries_transient_errors_before_success() {
    let attempts = AtomicUsize::new(0);
    let mut observer = RecordingObserver::new();
    let refreshed = execute_refresh_with_policy(
        &mut observer,
        2,
        &BTreeSet::from(["src/lib.rs".to_string()]),
        false,
        RefreshRetryPolicy {
            initial_delay: Duration::from_millis(0),
            max_delay: Duration::from_millis(0),
        },
        |_| {
            if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                Err("IO exception: Could not set lock on file".to_string())
            } else {
                Ok(skipped_response())
            }
        },
    )
    .unwrap();

    assert!(refreshed);
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
    assert_eq!(observer.retries.len(), 1);
    assert!(observer.retries[0].0);
    assert_eq!(observer.successes, vec![(2, 1, 0)]);
}

#[test]
fn refresh_retry_policy_stops_on_non_transient_errors() {
    let mut observer = RecordingObserver::new();
    let refreshed = execute_refresh_with_policy(
        &mut observer,
        1,
        &BTreeSet::from(["src/lib.rs".to_string()]),
        false,
        RefreshRetryPolicy {
            initial_delay: Duration::from_millis(0),
            max_delay: Duration::from_millis(0),
        },
        |_| Err("parser exploded".to_string()),
    )
    .unwrap();

    assert!(!refreshed);
    assert_eq!(
        observer.retries,
        vec![(false, "parser exploded".to_string(), 1, 1)]
    );
    assert!(observer.successes.is_empty());
}

#[test]
fn refresh_execution_plan_reresolves_managed_v2_active_generation() {
    let root = unique_temp_dir("codebase-graph-refresh-managed-reresolve");
    let state = root.join(".codebaseGraph");
    let storage = state.join("storage");
    let generation_one = storage.join("generations").join("gen-one");
    let generation_two = storage.join("generations").join("gen-two");
    fs::create_dir_all(&generation_one).unwrap();
    fs::create_dir_all(&generation_two).unwrap();
    fs::write(generation_one.join("READY"), "ready\n").unwrap();
    fs::write(generation_two.join("READY"), "ready\n").unwrap();
    fs::write(generation_one.join("graph.ldb"), b"db-one").unwrap();
    fs::write(generation_two.join("graph.ldb"), b"db-two").unwrap();
    fs::write(generation_one.join("manifest.json"), "{}\n").unwrap();
    fs::write(generation_two.join("manifest.json"), "{}\n").unwrap();
    fs::write(
        generation_one.join("metadata.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "generation_id": "one",
            "created_at_ms": 0,
            "published_at_ms": 0,
            "logical_size_bytes": 0,
            "physical_size_bytes": 0,
            "node_count": 0,
            "edge_count": 0
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        generation_two.join("metadata.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "generation_id": "two",
            "created_at_ms": 0,
            "published_at_ms": 0,
            "logical_size_bytes": 0,
            "physical_size_bytes": 0,
            "node_count": 0,
            "edge_count": 0
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        state.join("config.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "repo_root": root,
            "storage_root": storage,
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        storage.join("active.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "generation_id": "one",
            "activated_at_ms": 0,
        }))
        .unwrap(),
    )
    .unwrap();

    let selector = RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    };
    let runtime = resolve_runtime(&selector).unwrap();
    let plan = RefreshExecutionPlan::new(
        selector,
        MaterializeOptions {
            source_root: Some(runtime.repo_root.clone()),
            config: runtime.config_path.clone(),
            db: Some(runtime.db_path.clone()),
            manifest: Some(runtime.manifest_path.clone()),
            mode: "changed".to_string(),
            ..MaterializeOptions::default()
        },
    )
    .unwrap();

    let first = plan.resolve_options().unwrap();
    assert_eq!(
        first
            .db
            .as_deref()
            .map(fs::canonicalize)
            .transpose()
            .unwrap(),
        fs::canonicalize(generation_one.join("graph.ldb")).ok()
    );
    assert_eq!(
        first
            .manifest
            .as_deref()
            .map(fs::canonicalize)
            .transpose()
            .unwrap(),
        fs::canonicalize(generation_one.join("manifest.json")).ok()
    );

    fs::write(
        storage.join("active.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "generation_id": "two",
            "activated_at_ms": 1,
        }))
        .unwrap(),
    )
    .unwrap();

    let second = plan.resolve_options().unwrap();
    assert_eq!(
        second
            .db
            .as_deref()
            .map(fs::canonicalize)
            .transpose()
            .unwrap(),
        fs::canonicalize(generation_two.join("graph.ldb")).ok()
    );
    assert_eq!(
        second
            .manifest
            .as_deref()
            .map(fs::canonicalize)
            .transpose()
            .unwrap(),
        fs::canonicalize(generation_two.join("manifest.json")).ok()
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn refresh_service_disables_legacy_v1_auto_refresh_with_remediation() {
    let root = unique_temp_dir("codebase-graph-refresh-legacy-disabled");
    let state_dir = root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).unwrap();
    fs::write(
        state_dir.join("config.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 1,
            "repo_root": root,
        }))
        .unwrap(),
    )
    .unwrap();

    let mut service = start_refresh_service(
        RepoSelector {
            repo_root: Some(root.clone()),
            config_path: None,
            db_path: None,
            manifest_path: None,
        },
        RefreshServiceConfig::default(),
        RefreshCancellation::default(),
    );
    let state = service.state();

    let mut snapshot = state.snapshot();
    for _ in 0..50 {
        if !snapshot.enabled {
            break;
        }
        thread::sleep(Duration::from_millis(10));
        snapshot = state.snapshot();
    }

    assert!(!snapshot.enabled);
    assert_eq!(snapshot.backend, "disabled");
    assert!(snapshot
        .last_error
        .as_deref()
        .is_some_and(|error| error
            .contains("legacy installed graph storage requires reinstall before writes")));
    service.stop_and_join();
    let _ = fs::remove_dir_all(root);
}

#[test]
fn native_refresh_startup_reports_native_after_reconciliation() {
    let root = unique_temp_dir("codebase-graph-refresh-native-startup");
    let state_dir = root.join(".codebaseGraph");
    let storage_root = state_dir.join("storage");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(&state_dir).unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "pub fn native_startup_regression() -> bool { true }\n",
    )
    .unwrap();
    fs::write(
        state_dir.join("config.json"),
        serde_json::to_vec(&json!({
            "schema_version": 3,
            "repo_root": root,
            "storage_root": storage_root,
            "refresh": {"reconcile_interval_ms": 60_000},
        }))
        .unwrap(),
    )
    .unwrap();

    let selector = RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    };
    let mut service = start_refresh_service(
        selector.clone(),
        RefreshServiceConfig {
            backend: GraphRefreshBackend::Native,
            reconcile_interval: Duration::from_secs(60),
            explicit_overrides: RefreshConfigOverrides {
                backend: true,
                reconcile_interval: true,
                ..RefreshConfigOverrides::default()
            },
            ..RefreshServiceConfig::default()
        },
        RefreshCancellation::default(),
    );
    let state = service.state();

    let startup_deadline = Instant::now() + Duration::from_secs(20);
    let snapshot = loop {
        let snapshot = state.snapshot();
        if snapshot.last_successful_reconciliation_unix_ms.is_some()
            || snapshot.state == "blocked"
            || snapshot.state == "stopped"
        {
            break snapshot;
        }
        assert!(
            Instant::now() < startup_deadline,
            "native refresh startup did not complete: {:?}",
            snapshot
        );
        thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(snapshot.backend, "native", "{snapshot:?}");
    assert_eq!(snapshot.state, "running", "{snapshot:?}");
    assert!(
        snapshot.last_successful_reconciliation_unix_ms.is_some(),
        "native startup did not record a successful reconciliation: {snapshot:?}"
    );
    assert_eq!(snapshot.reconcile_interval_ms, 60_000);
    assert!(snapshot.last_error.is_none(), "{snapshot:?}");

    let runtime = resolve_refresh_runtime(&selector).unwrap();
    let lock_path = refresh_lock_path(&runtime);
    drop(runtime);
    service.stop_and_join();
    drop(state);

    let release_deadline = Instant::now() + Duration::from_secs(5);
    let released = loop {
        match try_open_locked(&lock_path, LockMode::Exclusive) {
            Ok(Some(lease)) => {
                drop(lease);
                break true;
            }
            Ok(None) if Instant::now() < release_deadline => {
                thread::sleep(Duration::from_millis(10));
            }
            Ok(None) => break false,
            Err(error) => panic!("failed to inspect refresh lease: {error}"),
        }
    };
    // A refresh spawn failure is optional: the committed native graph
    // remains readable even while API/Core/status clones retain its state.
    INJECT_REFRESH_SPAWN_FAILURE.with(|flag| flag.set(true));
    let (api, mut failed_runtime) = crate::api::CodebaseGraphApi::for_coordinator_owner(
        selector.clone(),
        Some(RefreshServiceConfig::default()),
        RefreshCancellation::default(),
    );
    let failed_state = failed_runtime.as_ref().unwrap().state();
    assert_eq!(failed_state.snapshot().backend, "failed");
    let response = api
        .execute_operation(&crate::api::OperationRequest::Health(
            crate::api::HealthRequest {
                repo: selector.clone(),
                refresh_status: None,
                output_format: crate::api::OutputFormat::Typed,
                confirm_legacy_quiescence: false,
            },
        ))
        .unwrap();
    assert_eq!(response.payload["graph_readable"], true);
    failed_runtime.as_mut().unwrap().stop_and_join();
    let cleanup = fs::remove_dir_all(&root);
    assert!(released, "refresh service did not release its lease");
    assert!(cleanup.is_ok(), "refresh test cleanup failed: {cleanup:?}");
}

#[test]
fn refresh_runtime_releases_startup_read_lease_before_entering_a_watch_loop() {
    let root = unique_temp_dir("codebase-graph-refresh-release-lease");
    let state = root.join(".codebaseGraph");
    let storage = state.join("storage");
    let generation_one = storage.join("generations").join("gen-one");
    fs::create_dir_all(&generation_one).unwrap();
    fs::write(generation_one.join("READY"), "ready\n").unwrap();
    fs::write(generation_one.join("graph.ldb"), b"db").unwrap();
    fs::write(generation_one.join("manifest.json"), "{}\n").unwrap();
    fs::write(generation_one.join("lease.lock"), b"").unwrap();
    fs::write(
        generation_one.join("metadata.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "generation_id": "one",
            "created_at_ms": 0,
            "published_at_ms": 0,
            "logical_size_bytes": 0,
            "physical_size_bytes": 0,
            "node_count": 0,
            "edge_count": 0
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        state.join("config.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "repo_root": root,
            "storage_root": storage,
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        storage.join("active.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "generation_id": "one",
            "activated_at_ms": 0,
        }))
        .unwrap(),
    )
    .unwrap();

    let runtime = resolve_refresh_runtime(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    })
    .unwrap();
    assert_eq!(runtime.active_generation.as_deref(), Some("one"));
    let exclusive = try_open_locked(generation_one.join("lease.lock"), LockMode::Exclusive)
        .unwrap()
        .expect("refresh runtime must not retain a generation read lease");
    drop(exclusive);
    drop(runtime);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn refresh_runtime_releases_direct_read_lease_before_entering_a_watch_loop() {
    let root = unique_temp_dir("codebase-graph-refresh-release-direct-lease");
    fs::create_dir_all(&root).unwrap();
    let db_path = root.join("graph.ldb");
    let manifest_path = root.join("manifest.json");
    fs::write(&db_path, b"db").unwrap();
    fs::write(&manifest_path, "{}\n").unwrap();

    let runtime = resolve_refresh_runtime(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: Some(db_path.clone()),
        manifest_path: Some(manifest_path.clone()),
    })
    .unwrap();
    assert_eq!(runtime.storage_format(), "direct");
    let lock_path = DirectLayout::new(db_path, manifest_path).writer_lock_path();
    let exclusive = try_open_locked(lock_path, LockMode::Exclusive)
        .unwrap()
        .expect("refresh runtime must not retain a direct read lease");
    drop(exclusive);
    drop(runtime);
    let _ = fs::remove_dir_all(root);
}
