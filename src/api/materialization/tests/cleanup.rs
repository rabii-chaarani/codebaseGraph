use super::super::execution::acknowledge_refresh_noop;
use super::super::manifest::write_manifest;
use super::super::options::capture_materialization_identity;
use super::super::publication::POST_DIRECT_CLEANUP_HOOK;
use super::super::report::defer_artifact_maintenance;
use super::super::storage::{prepare_storage_execution, run_root_from_candidate, StorageExecution};
use super::super::{
    build_request, execute_materialization, MaterializationIntent, MaterializeOptions,
};
use super::{
    assert_published_graph_readable, committed_artifact_fixture, empty_test_response,
    unique_temp_dir,
};
use crate::artifact_store::ArtifactStore;
use crate::protocol::NativeSyntaxMaterializationResponse;
use crate::storage::direct::DirectStore;
use crate::storage::layout::direct::DirectLayout;
use crate::storage::managed::GraphStorage;
use crate::storage::run_workspace::{RunPhase, RunWorkspace};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[test]
fn dc_epoch_manifest_finalization_advances_tracked_reference_domain() {
    use crate::storage::layout::{create_fresh_reference_root, managed::ManagedLayout};
    use crate::storage::locks::{open_locked, LockMode};
    use {
        crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
        crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
        crate::storage::maintenance::lifecycle::ownership::EpochObservation,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    };
    let root = unique_temp_dir("epoch-finalization-manifest");
    fs::create_dir_all(&root).unwrap();
    let storage = root.join("storage");
    let fresh = create_fresh_reference_root(&storage).unwrap().unwrap();
    let layout = ManagedLayout::new(&storage);
    layout.ensure_roots().unwrap();
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let domain = ReferenceDomain::managed(&layout).unwrap();
    assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    drop(writer);
    let before = match observe_reference_epoch(&domain).unwrap() {
        EpochObservation::Verified(epoch) => epoch,
        other => panic!("{other:?}"),
    };
    let path = layout
        .generations_root()
        .join("gen-finalization/manifest.json");
    let mut request = build_request(&MaterializeOptions {
        source_root: Some(root.clone()),
        db: Some(storage.join("candidate.ldb")),
        manifest: Some(path.clone()),
        ..MaterializeOptions::default()
    })
    .unwrap();
    request.artifact_root = layout.artifacts_root().to_string_lossy().into_owned();
    let manifest = write_manifest(&path, &request, &BTreeMap::new(), None, None).unwrap();
    assert!(manifest.files.is_empty());
    assert!(path.is_file());
    let after = match observe_reference_epoch(&domain).unwrap() {
        EpochObservation::Verified(epoch) => epoch,
        other => panic!("{other:?}"),
    };
    assert!(after.counter() > before.counter());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn refresh_noop_aborts_prepared_writer_when_storage_identity_rebinds() {
    let root = unique_temp_dir("codebase-graph-materialization-noop-rebind");
    let storage_one = root.join("storage-one");
    let storage_two = root.join("storage-two");
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&storage_one).unwrap();
    fs::create_dir_all(&storage_two).unwrap();
    fs::create_dir_all(&state).unwrap();
    let config_path = state.join("config.json");
    let write_config = |storage: &Path, configured_root: &Path| {
        fs::write(
            &config_path,
            serde_json::to_vec(&json!({
                "schema_version": 3,
                "repo_root": configured_root,
                "storage_root": storage,
            }))
            .unwrap(),
        )
        .unwrap();
    };
    write_config(&storage_one, &root);
    let options = MaterializeOptions {
        source_root: Some(root.clone()),
        config: Some(config_path.clone()),
        storage_root: Some(storage_one.clone()),
        intent: MaterializationIntent::Refresh,
        ..MaterializeOptions::default()
    };
    let identity = capture_materialization_identity(&options)
        .unwrap()
        .expect("bound refresh should capture identity");
    let execution = prepare_storage_execution(&options).unwrap();
    let active_pointer = GraphStorage::managed(storage_one.clone())
        .layout()
        .active_pointer_path();
    assert!(!active_pointer.exists());

    write_config(&storage_two, &root);
    let mut response = NativeSyntaxMaterializationResponse::skipped(
        BTreeMap::new(),
        crate::protocol::ManifestDiff {
            added: Vec::new(),
            modified: Vec::new(),
            unchanged: Vec::new(),
            deleted: Vec::new(),
            force_rebuild: false,
        },
        Vec::new(),
        Vec::new(),
        BTreeMap::new(),
    );
    let error = acknowledge_refresh_noop(execution, Some(&identity), &mut response).unwrap_err();
    assert!(error.contains("storage root changed"));
    assert!(!active_pointer.exists());
    assert!(fs::read_dir(
        GraphStorage::managed(storage_one.clone())
            .layout()
            .runs_root()
    )
    .unwrap()
    .next()
    .is_none());

    let other_root = unique_temp_dir("codebase-graph-materialization-noop-root-rebind");
    fs::create_dir_all(&other_root).unwrap();
    write_config(&storage_one, &root);
    let execution = prepare_storage_execution(&options).unwrap();
    write_config(&storage_one, &other_root);
    let mut response = NativeSyntaxMaterializationResponse::skipped(
        BTreeMap::new(),
        crate::protocol::ManifestDiff {
            added: Vec::new(),
            modified: Vec::new(),
            unchanged: Vec::new(),
            deleted: Vec::new(),
            force_rebuild: false,
        },
        Vec::new(),
        Vec::new(),
        BTreeMap::new(),
    );
    let error = acknowledge_refresh_noop(execution, Some(&identity), &mut response).unwrap_err();
    assert!(
        error.contains("repository root") || error.contains("conflicts with install config root")
    );
    assert!(!active_pointer.exists());

    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(other_root);
}

#[test]
fn deferred_artifact_collection_preserves_unregistered_foreign_state() {
    let root = unique_temp_dir("unregistered-artifacts");
    let retained_key = "a".repeat(64);
    let stale_key = "b".repeat(64);
    let retained_dir = root.join("aa").join(&retained_key);
    let stale_dir = root.join("bb").join(&stale_key);
    fs::create_dir_all(&retained_dir).unwrap();
    fs::create_dir_all(&stale_dir).unwrap();
    fs::write(retained_dir.join("partition.json"), "retained").unwrap();
    fs::write(stale_dir.join("partition.json"), "stale").unwrap();
    let mut response = empty_test_response();
    defer_artifact_maintenance(&mut response);
    let summary = response.maintenance.unwrap();
    assert!(summary.pending);
    assert!(summary.inventory_status.is_none());
    assert!(summary.bytes.unknown.allocated_bytes.is_none());
    assert!(summary
        .reasons
        .iter()
        .any(|reason| reason == "artifact_collection_requires_owned_maintenance"));
    let authority_error = ArtifactStore::new(&root)
        .delete_key(&stale_key)
        .unwrap_err();
    assert!(authority_error
        .to_string()
        .contains("requires_current_maintenance_authority"));
    assert!(!summary.requested);
    assert!(!summary.running);
    assert_eq!(
        fs::read(retained_dir.join("partition.json")).unwrap(),
        b"retained"
    );
    assert_eq!(
        fs::read(stale_dir.join("partition.json")).unwrap(),
        b"stale"
    );
    fs::remove_dir_all(root).unwrap();
}

fn verify_committed_artifact_deferral(managed: bool) {
    let (root, options, artifact_root) = committed_artifact_fixture(managed);
    // This residue was introduced outside the producing protocol and must
    // survive. It reproduced the old authorityless postcommit GC failure.
    let stale_key = "b".repeat(64);
    let foreign_payload = artifact_root
        .join("bb")
        .join(stale_key)
        .join("partition.json");
    fs::create_dir_all(foreign_payload.parent().unwrap()).unwrap();
    fs::write(&foreign_payload, "foreign unvalidated payload").unwrap();
    fs::write(root.join("src/lib.rs"), "pub fn second_version() {}\n").unwrap();
    let (_, response) = execute_materialization(&options)
        .expect("committed publication must survive deferred artifact GC");
    assert!(response.database_written);
    assert_eq!(
        response.storage_format,
        if managed { "managed_v2" } else { "direct" }
    );
    let summary = response.maintenance.as_ref().unwrap();
    assert!(summary.pending);
    assert!(summary
        .reasons
        .iter()
        .any(|reason| reason == "artifact_collection_requires_owned_maintenance"));
    assert!(summary.last_attempt.is_none());
    assert!(summary.bytes.total.allocated_bytes.is_none());
    assert_eq!(
        fs::read_to_string(&foreign_payload).unwrap(),
        "foreign unvalidated payload"
    );
    assert_published_graph_readable(&options, &response);
    // The new optional field must decode old worker/native responses.
    let mut old_payload = serde_json::to_value(&response).unwrap();
    old_payload.as_object_mut().unwrap().remove("maintenance");
    assert!(
        serde_json::from_value::<NativeSyntaxMaterializationResponse>(old_payload)
            .unwrap()
            .maintenance
            .is_none()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn committed_direct_graph_survives_deferred_artifact_collection() {
    verify_committed_artifact_deferral(false);
}

#[test]
fn committed_managed_graph_survives_deferred_artifact_collection() {
    verify_committed_artifact_deferral(true);
}

#[test]
fn committed_direct_graph_survives_real_workspace_cleanup_failure() {
    let (root, options, _) = committed_artifact_fixture(false);
    POST_DIRECT_CLEANUP_HOOK.with(|hook| {
        hook.set(Some(|run_root| {
            fs::write(
                run_root.join("cleanup-barrier.json"),
                "invalid barrier fixture",
            )
            .unwrap();
        }))
    });
    fs::write(
        root.join("src/lib.rs"),
        "pub fn after_cleanup_failure() {}\n",
    )
    .unwrap();
    let (_, response) =
        execute_materialization(&options).expect("cleanup failure must not undo committed result");
    assert!(response.database_written);
    assert!(response.cleanup_pending);
    assert_eq!(response.pending_runs, 1);
    let summary = response.maintenance.as_ref().unwrap();
    assert!(summary.pending);
    assert!(summary
        .errors
        .iter()
        .any(|error| error.contains("invalid run cleanup barrier")));
    assert!(response
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.starts_with("cleanup pending:")));
    assert_published_graph_readable(&options, &response);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn direct_abort_retains_candidate_staging_and_phase_evidence_while_lease_is_held() {
    let root = unique_temp_dir("codebase-graph-protected-direct-abort");
    let layout = DirectLayout::new(root.join("graph.ldb"), root.join("manifest.json"));
    let store = DirectStore::new(layout.clone()).unwrap();
    let session = store.begin_write().unwrap();
    let db_candidate = session.db_candidate_path();
    fs::write(&db_candidate, "partial-db").unwrap();
    let phase_root = session.phase_workspace_root();
    let phase_workspace = phase_root.join("phase-test");
    let lifecycle = phase_workspace.join(".lifecycle-test");
    fs::create_dir_all(&lifecycle).unwrap();
    let request_path = phase_workspace.join("request.json");
    fs::write(&request_path, "retained request").unwrap();
    let lease = fs::OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(lifecycle.join("lease"))
        .unwrap();
    fs2::FileExt::lock_exclusive(&lease).unwrap();
    let mut workspace = RunWorkspace::create(root.join("direct-runs"), None).unwrap();
    workspace.set_cleanup_barrier(phase_root).unwrap();
    let staging_file = workspace.staging_root().join("partial.json");
    fs::write(&staging_file, "[]").unwrap();
    let error = StorageExecution::Direct {
        db_path: layout.db_path().to_path_buf(),
        manifest_path: layout.manifest_path().to_path_buf(),
        artifact_root: layout.artifact_root_path(),
        session,
        workspace,
        previous_manifest: None,
    }
    .abort_with_cleanup("guardian unavailable".into());
    assert!(error.contains("containment_unknown"), "{error}");
    assert!(db_candidate.exists());
    assert!(staging_file.exists());
    assert!(request_path.exists());
    assert!(lifecycle.join("lease").exists());
    drop(lease);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn prepublication_failures_close_managed_runs_and_clean_legacy_direct_run_state() {
    for phase in ["parsing", "staging", "database", "candidate_validation"] {
        let root = unique_temp_dir(&format!("codebase-graph-cleanup-{phase}"));
        let managed_root = root.join("managed");
        let managed_store = GraphStorage::managed(&managed_root);
        let managed_session = managed_store.begin_write().unwrap();
        let managed_candidate = managed_session.candidate_db_path();
        let managed_run = run_root_from_candidate(managed_session.candidate.paths().root());
        fs::write(&managed_candidate, "partial-db").unwrap();
        let managed_error = StorageExecution::Managed {
            artifact_root: managed_store.layout().artifacts_root(),
            session: managed_session,
            previous_manifest: None,
            store: managed_store.clone(),
        }
        .abort_with_cleanup(format!("{phase} failed"));
        assert_eq!(managed_error, format!("{phase} failed"));
        // A registered owner publishes abort closure and leaves disposal
        // to bounded collection. This manual, unreceipted payload conveys
        // no deletion authority and must remain byte-for-byte intact.
        assert!(managed_run.join(".workspace.binding").is_file());
        let journal: crate::storage::run_workspace::RunJournal =
            serde_json::from_slice(&fs::read(managed_run.join("journal.json")).unwrap()).unwrap();
        assert_eq!(journal.phase, RunPhase::Failed);
        assert_eq!(fs::read(&managed_candidate).unwrap(), b"partial-db");
        let domain = crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::managed(
            managed_store.layout(),
        )
        .unwrap();
        let memory = crate::storage::maintenance::collection::budget::CleanupMemory::new(
            crate::storage::maintenance::MAINTENANCE_MEMORY_BYTES,
        )
        .unwrap();
        crate::storage::maintenance::lifecycle::controls::prepare_terminal_workspace_boxed(
            &managed_run,
            &domain,
            &memory,
        )
        .unwrap();

        let direct_layout = DirectLayout::new(root.join("graph.ldb"), root.join("manifest.json"));
        let direct_store = DirectStore::new(direct_layout.clone()).unwrap();
        let direct_session = direct_store.begin_write().unwrap();
        fs::write(direct_session.db_candidate_path(), "partial-db").unwrap();
        let direct_workspace = RunWorkspace::create(root.join("direct-runs"), None).unwrap();
        fs::write(direct_workspace.staging_root().join("partial.json"), "[]").unwrap();
        let direct_error = StorageExecution::Direct {
            db_path: direct_layout.db_path().to_path_buf(),
            manifest_path: direct_layout.manifest_path().to_path_buf(),
            artifact_root: direct_layout.artifact_root_path(),
            session: direct_session,
            workspace: direct_workspace,
            previous_manifest: None,
        }
        .abort_with_cleanup(format!("{phase} failed"));
        assert_eq!(direct_error, format!("{phase} failed"));
        assert!(!direct_layout.db_candidate_path().exists());
        assert!(!direct_layout.manifest_candidate_path().exists());
        assert!(fs::read_dir(root.join("direct-runs"))
            .unwrap()
            .next()
            .is_none());
        let _ = fs::remove_dir_all(root);
    }
}

#[cfg(unix)]
#[test]
fn cleanup_errors_are_appended_without_hiding_the_primary_failure() {
    use std::os::unix::fs::symlink;

    let root = unique_temp_dir("codebase-graph-cleanup-error-reporting");
    let store = GraphStorage::managed(root.join("storage"));
    let session = store.begin_write().unwrap();
    let outside = root.join("outside.txt");
    fs::write(&outside, "keep").unwrap();
    symlink(
        &outside,
        run_root_from_candidate(session.candidate.paths().root()).join("blocked-link"),
    )
    .unwrap();

    let error = StorageExecution::Managed {
        artifact_root: store.layout().artifacts_root(),
        session,
        previous_manifest: None,
        store,
    }
    .abort_with_cleanup("staging failed".to_string());

    assert!(error.contains("staging failed"));
    assert!(error.contains("cleanup failed"));
    assert_eq!(fs::read_to_string(outside).unwrap(), "keep");
}
