use super::run_poll_watch_until_with_snapshot;
use crate::api::{
    contracts::RefreshLoopConfig,
    refresh::{
        batch::WatchChangeBatch, filter::WatchEventFilter, schedule::WatchLoopHooks,
        snapshot::watch_file_snapshot,
    },
};
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn unique_temp_dir() -> PathBuf {
    std::env::temp_dir().join(format!(
        "codebase-graph-poll-startup-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn poll_watch_catches_edits_made_during_startup_reconciliation() {
    let root = unique_temp_dir();
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.py");
    fs::write(&source, "print(0)\n").unwrap();
    let filter = WatchEventFilter::from_options(
        &root,
        &crate::api::materialization::MaterializeOptions {
            source_root: Some(root.clone()),
            ..Default::default()
        },
    )
    .unwrap();

    // The poll baseline is captured before the startup reconciliation. An edit
    // during that reconciliation must still be visible to the watch loop.
    let startup_snapshot = watch_file_snapshot(&filter).unwrap();
    fs::write(&source, "print(123)\n").unwrap();

    let refreshed_paths = Arc::new(Mutex::new(Vec::new()));
    let refreshed_paths_in_callback = Arc::clone(&refreshed_paths);
    let refresh_calls = Arc::new(AtomicUsize::new(0));
    let refresh_calls_in_callback = Arc::clone(&refresh_calls);
    let before = |_batch: &WatchChangeBatch| {};
    let retry_delay = || Duration::from_millis(1);
    let hooks = WatchLoopHooks {
        should_stop: &|| false,
        restart_on_config: false,
        before_refresh: &before,
        retry_delay: &retry_delay,
    };
    let mut refresh = move |batch: &WatchChangeBatch| {
        refresh_calls_in_callback.fetch_add(1, Ordering::SeqCst);
        refreshed_paths_in_callback
            .lock()
            .unwrap()
            .extend(batch.paths.iter().cloned());
        Ok(true)
    };

    run_poll_watch_until_with_snapshot(
        RefreshLoopConfig {
            poll_interval: Duration::from_millis(1),
            debounce: Duration::from_millis(0),
            max_wait: Duration::from_millis(2),
            max_iterations: Some(1),
        },
        &filter,
        Some(Duration::from_millis(20)),
        hooks,
        &mut refresh,
        startup_snapshot,
    )
    .unwrap();

    assert_eq!(refresh_calls.load(Ordering::SeqCst), 1);
    assert!(refreshed_paths
        .lock()
        .unwrap()
        .contains(&"main.py".to_string()));
    let _ = fs::remove_dir_all(root);
}
