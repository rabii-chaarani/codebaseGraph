use super::super::execute_materialization;
use super::super::publication::{POST_MANAGED_RECONCILE_HOOK, POST_MANAGED_SNAPSHOT_DROP_HOOK};
#[cfg(unix)]
use super::unique_temp_dir;
use super::{assert_published_graph_readable, committed_artifact_fixture};
use crate::storage::managed::{GraphStorage, ManagedStore, ManagedWriteSession};
use crate::storage::run_workspace::RunPhase;
use std::fs;

thread_local! {
    static MANAGED_SNAPSHOT_RELEASE_OBSERVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[test]
fn managed_committed_native_result_survives_real_run_disposal_failure() {
    let (root, options, _) = committed_artifact_fixture(true);
    crate::storage::managed::set_managed_cleanup_hook(|run| {
        fs::write(run.join("cleanup-barrier.json"), b"invalid cleanup barrier").unwrap();
    });
    fs::write(
        root.join("src/lib.rs"),
        "pub fn managed_cleanup_pending_symbol() {}\n",
    )
    .unwrap();
    let (_, response) = execute_materialization(&options)
        .expect("verified committed graph must survive optional run disposal failure");
    assert!(response.database_written);
    assert!(response.cleanup_pending);
    assert_eq!(
        response.pending_runs, 1,
        "same run counted more than once across publication/reconcile"
    );
    let summary = response.maintenance.as_ref().unwrap();
    assert!(summary.pending);
    assert!(!summary.requested);
    assert!(!summary.observation_complete);
    assert!(
        summary
            .errors
            .iter()
            .any(|e| e.contains("invalid run cleanup barrier")),
        "{summary:?}"
    );
    assert!(response
        .diagnostics
        .iter()
        .any(|d| d.starts_with("cleanup pending:")));
    assert_published_graph_readable(&options, &response);
    let store = GraphStorage::managed(options.storage_root.as_ref().unwrap());
    for entry in fs::read_dir(store.layout().runs_root()).unwrap() {
        let entry = entry.unwrap();
        if entry.path().join("cleanup-barrier.json").exists() {
            fs::remove_file(entry.path().join("cleanup-barrier.json")).unwrap();
        }
    }
    store.cleanup().unwrap();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_native_pointer_error_is_primary_and_retains_publishing_evidence() {
    use crate::storage::managed::{inject_managed_fault, ManagedFault};
    let (root, options, _) = committed_artifact_fixture(true);
    fs::write(
        root.join("src/lib.rs"),
        "pub fn uncertain_managed_publication() {}\n",
    )
    .unwrap();
    let fault = inject_managed_fault(ManagedFault::PointerAfterRename);
    let error = execute_materialization(&options).unwrap_err();
    assert!(
        error.starts_with("failed to publish managed graph generation:"),
        "{error}"
    );
    assert!(error.contains("after rename"));
    drop(fault);
    let store = GraphStorage::managed(options.storage_root.as_ref().unwrap());
    let active = store.read_active_generation().unwrap().unwrap();
    let generation = store.layout().generation(&active.generation_id).unwrap();
    assert!(!generation.retired_path().exists());
    let runs = fs::read_dir(store.layout().runs_root())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|path| {
            let journal: crate::storage::run_workspace::RunJournal =
                serde_json::from_slice(&fs::read(path.join("journal.json")).unwrap()).unwrap();
            journal.phase == RunPhase::Publishing
        })
        .collect::<Vec<_>>();
    // Genuine closed terminal workspaces may await bounded collection;
    // exactly one actual Publishing transaction must retain this failure.
    assert_eq!(runs.len(), 1);
    let journal = fs::read(runs[0].join("journal.json")).unwrap();
    assert_eq!(
        serde_json::from_slice::<crate::storage::run_workspace::RunJournal>(&journal)
            .unwrap()
            .phase,
        RunPhase::Publishing
    );
    assert!(crate::api::graph_read::count_graph_nodes(&generation.db_path()).unwrap() > 0);
    assert_eq!(fs::read(runs[0].join("journal.json")).unwrap(), journal);
    store.cleanup().unwrap();
    assert!(!runs[0].exists());
    fs::remove_dir_all(root).unwrap();
}

fn assert_managed_snapshot_released_with_writer_owned(
    session: &ManagedWriteSession,
    store: &ManagedStore,
    generation: &str,
) {
    use crate::storage::locks::{try_open_existing_locked, LockMode};
    assert!(session.writer_lease().unwrap().is_current().unwrap());
    assert!(
        try_open_existing_locked(&store.layout().writer_lock_path(), LockMode::Exclusive)
            .unwrap()
            .is_none(),
        "actual publishing writer was released early"
    );
    let paths = store.layout().generation(generation).unwrap();
    let generation_lease =
        try_open_existing_locked(&paths.lease_path(), LockMode::Exclusive).unwrap();
    assert!(
        generation_lease.is_some(),
        "validation snapshot still owns its actual generation lease"
    );
    drop(generation_lease);
    MANAGED_SNAPSHOT_RELEASE_OBSERVED.with(|observed| observed.set(true));
}

#[test]
fn managed_native_postreconcile_active_change_remains_primary() {
    let (root, options, _) = committed_artifact_fixture(true);
    MANAGED_SNAPSHOT_RELEASE_OBSERVED.with(|observed| observed.set(false));
    POST_MANAGED_SNAPSHOT_DROP_HOOK
        .with(|hook| hook.set(Some(assert_managed_snapshot_released_with_writer_owned)));
    POST_MANAGED_RECONCILE_HOOK.with(|hook| {
        hook.set(Some(|_, store| {
            let _state = crate::storage::locks::open_locked(
                store.layout().state_lock_path(),
                crate::storage::locks::LockMode::Exclusive,
            )
            .unwrap();
            crate::storage::atomic::write_json_atomically(
                &store.layout().active_pointer_path(),
                &crate::storage::managed::ActiveGeneration {
                    schema_version: 2,
                    generation_id: "unexpected-active".into(),
                    published_at: "fixture".into(),
                    activated_at_ms: 0,
                },
            )
            .unwrap();
        }))
    });
    fs::write(
        root.join("src/lib.rs"),
        "pub fn changed_before_report() {}\n",
    )
    .unwrap();
    let error = execute_materialization(&options).unwrap_err();
    assert!(error.starts_with("managed publish activated"), "{error}");
    assert!(error.contains("unexpected-active"), "{error}");
    assert!(
        MANAGED_SNAPSHOT_RELEASE_OBSERVED.with(|observed| observed.get()),
        "error-path snapshot release was not observed"
    );
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn bounded_measurement_counts_actual_native_graph_and_active_cache_without_following_foreign_link()
{
    use crate::storage::maintenance::collection::budget::CleanupMemory;
    let (root, options, _) = committed_artifact_fixture(true);
    let outside = unique_temp_dir("measure-outside");
    fs::create_dir_all(&outside).unwrap();
    let sentinel = outside.join("source-sentinel");
    fs::write(&sentinel, b"foreign source must remain untouched").unwrap();
    let state = root.join(".codebaseGraph");
    let target = crate::storage::inventory::MaintenanceTarget {
        repository_root: root.clone(),
        state_root: state.clone(),
        storage_root: options.storage_root.clone(),
        direct_pair: None,
        config_path: None,
    };
    let memory = CleanupMemory::new(crate::storage::maintenance::MAINTENANCE_MEMORY_BYTES).unwrap();
    let (_, _, _, _, _, deferred_before) =
        crate::storage::maintenance::observe_bytes_for_test(&target, &memory, &|| false).unwrap();
    std::os::unix::fs::symlink(&outside, state.join("foreign-link")).unwrap();
    let foreign_json = state.join("caller-owned.json");
    fs::write(&foreign_json, b"{\"caller\":\"preserve unknown state\"}").unwrap();
    let store = GraphStorage::managed(options.storage_root.as_ref().unwrap());
    let unknown_key = "f".repeat(64);
    let unknown_root = store
        .layout()
        .artifacts_root()
        .join("ff")
        .join(&unknown_key);
    fs::create_dir_all(&unknown_root).unwrap();
    let unknown_payload = unknown_root.join("artifact.json");
    fs::write(&unknown_payload, b"unreceipted caller payload").unwrap();
    let pointer_before = fs::read(store.layout().active_pointer_path()).unwrap();

    let floor = memory.used();
    let (graph, cache, complete, references, unknown, deferred) =
        crate::storage::maintenance::observe_bytes_for_test(&target, &memory, &|| false).unwrap();
    assert!(graph.logical_bytes.is_some_and(|bytes| bytes > 0));
    assert!(cache.logical_bytes.is_some_and(|bytes| bytes > 0));
    // Skipping the foreign symlink/unregistered subtree leaves the whole
    // unknown category unmeasurable; observed leaf bytes are not its total.
    assert_eq!(unknown.logical_bytes, None);
    assert_eq!(unknown.allocated_bytes, None);
    // The producer may already have genuine deferred terminal work. Adding
    // unknown caller state must not reclassify its bytes as deferred work.
    assert_eq!(deferred.logical_bytes, deferred_before.logical_bytes);
    assert_eq!(deferred.allocated_bytes, deferred_before.allocated_bytes);
    assert_eq!(
        fs::read(&unknown_payload).unwrap(),
        b"unreceipted caller payload"
    );
    assert_eq!(
        fs::read(&foreign_json).unwrap(),
        b"{\"caller\":\"preserve unknown state\"}"
    );
    assert!(
        references,
        "actual active manifest references were not observed"
    );
    assert!(!complete, "foreign symlink uncertainty was hidden");
    assert_eq!(memory.used(), floor, "advisory buffers escaped observation");
    assert!(memory.peak() <= memory.limit());
    assert_eq!(
        fs::read(store.layout().active_pointer_path()).unwrap(),
        pointer_before
    );
    assert_eq!(
        fs::read(&sentinel).unwrap(),
        b"foreign source must remain untouched"
    );
    let read = store.open_read().unwrap();
    assert!(crate::api::graph_read::count_graph_nodes(&read.db_path).unwrap() > 0);
    drop(read);
    let tiny = CleanupMemory::new(4096).unwrap();
    let tiny_floor = tiny.used();
    assert!(
        crate::storage::maintenance::observe_bytes_for_test(&target, &tiny, &|| false).is_err()
    );
    assert_eq!(tiny.used(), tiny_floor);
    let (_, _, cancelled, _, _, _) =
        crate::storage::maintenance::observe_bytes_for_test(&target, &memory, &|| true).unwrap();
    assert!(!cancelled);
    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(outside).unwrap();
}

#[test]
fn managed_native_verification_snapshot_drops_before_writer_release() {
    let (root, options, _) = committed_artifact_fixture(true);
    MANAGED_SNAPSHOT_RELEASE_OBSERVED.with(|observed| observed.set(false));
    POST_MANAGED_SNAPSHOT_DROP_HOOK
        .with(|hook| hook.set(Some(assert_managed_snapshot_released_with_writer_owned)));
    fs::write(root.join("src/lib.rs"), "pub fn no_hidden_janitor() {}\n").unwrap();
    let (_, response) = execute_materialization(&options).unwrap();
    assert!(
        MANAGED_SNAPSHOT_RELEASE_OBSERVED.with(|observed| observed.get()),
        "snapshot release was not observed before writer release"
    );
    assert_published_graph_readable(&options, &response);
    fs::remove_dir_all(root).unwrap();
}
