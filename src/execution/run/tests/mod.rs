use super::*;
use crate::protocol::{ManifestEntry, NativeManifest, OntologySchema};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn dc_s2_public_pipeline_keeps_use_guards_through_final_result_assembly() {
    use std::sync::mpsc;
    use std::time::Duration;
    use {
        crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease,
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease,
    };
    let root = unique_temp_dir("codebase-graph-s2-public-operation");
    let source = root.join("repo");
    let state = root.join("state");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("lib.rs"), "pub fn guarded() {}\n").unwrap();
    let fresh = crate::storage::layout::create_fresh_reference_root(&state)
        .unwrap()
        .unwrap();
    let layout = crate::storage::layout::managed::ManagedLayout::new(&state);
    layout.ensure_roots().unwrap();
    let writer = crate::storage::locks::open_locked(
        layout.writer_lock_path(),
        crate::storage::locks::LockMode::Exclusive,
    )
    .unwrap();
    let domain =
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::managed(&layout)
            .unwrap();
    assert!(
        crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain(
            &domain, &fresh, &writer
        )
        .unwrap()
    );
    drop(writer);
    let before =
        match crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(&domain)
            .unwrap()
        {
            crate::storage::maintenance::lifecycle::ownership::EpochObservation::Verified(
                epoch,
            ) => epoch,
            other => panic!("{other:?}"),
        };
    let mut request = request(&source, &state, None, Vec::new());
    request.artifact_root = layout.artifacts_root().to_string_lossy().into_owned();
    let artifact = request.resolved_artifact_root();
    let database = PathBuf::from(&request.db_path);
    let (ready_tx, ready_rx) = mpsc::channel();
    let (resume_tx, resume_rx) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        OPERATION_FINISHED_HOOK.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move || {
                ready_tx.send(()).unwrap();
                resume_rx.recv_timeout(Duration::from_secs(30)).unwrap();
            }))
        });
        execute_materialization_pipeline(&request)
    });
    ready_rx.recv_timeout(Duration::from_secs(60)).unwrap();
    assert!(artifact.is_dir());
    assert!(matches!(
        crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(&domain)
            .unwrap(),
        crate::storage::maintenance::lifecycle::ownership::EpochObservation::Pending(_)
    ));
    assert!(ArtifactUseLease::try_exclusive(&artifact)
        .unwrap()
        .is_none());
    assert!(DatabaseUseLease::try_exclusive(&database)
        .unwrap()
        .is_none());
    resume_tx.send(()).unwrap();
    assert!(worker.join().unwrap().unwrap().database_written);
    assert!(ArtifactUseLease::try_exclusive(&artifact)
        .unwrap()
        .is_some());
    assert!(DatabaseUseLease::try_exclusive(&database)
        .unwrap()
        .is_some());
    let after =
        match crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(&domain)
            .unwrap()
        {
            crate::storage::maintenance::lifecycle::ownership::EpochObservation::Verified(
                epoch,
            ) => epoch,
            other => panic!("{other:?}"),
        };
    assert!(after.counter() > before.counter());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dc_s2_pure_planning_does_not_create_use_coordination_files() {
    let root = unique_temp_dir("codebase-graph-s2-pure-plan");
    let source = root.join("repo");
    let state = root.join("state");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("lib.rs"), "pub fn planned() {}\n").unwrap();
    let request = request(&source, &state, None, Vec::new());
    crate::execution::plan_materialization(&request).unwrap();
    assert!(!request.resolved_artifact_root().exists());
    // Scan keeps its established snapshot/staging behavior; pure planning
    // adds neither artifact-use nor database-use coordination files.
    if state.exists() {
        assert!(!fs::read_dir(&state).unwrap().any(|entry| entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".database-use-")));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn scanned_payload_completes_materialization_after_source_removal() {
    let root = unique_temp_dir("codebase-graph-scanned-pipeline");
    let source_root = root.join("repository");
    let state_root = root.join("state");
    fs::create_dir_all(source_root.join("src")).expect("source directory should be created");
    fs::create_dir_all(&state_root).expect("state directory should be created");
    fs::write(
        source_root.join("src/lib.rs"),
        "pub fn scanned_pipeline() -> bool { true }\n",
    )
    .expect("source file should be written");
    let request = request(&source_root, &state_root, None, Vec::new());
    let mut timings = BTreeMap::new();
    let scan = crate::scan::scan_sources(&request).expect("scan should succeed");
    timings.insert("scan_seconds".to_string(), 0.0);

    fs::remove_dir_all(&source_root).expect("source repository should be removed");

    let response = execute_scanned_materialization(scan, timings)
        .expect("scanned payload should complete the pipeline");
    assert!(response.database_written);
    assert_eq!(response.rebuilt_entries.len(), 1);
    assert_eq!(response.materialized_entries.len(), 1);
    assert!(Path::new(&request.db_path).exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn unchanged_partitions_reuse_artifacts_without_reparsing() {
    let root = unique_temp_dir("codebase-graph-artifact-reuse");
    let source_root = root.join("repository");
    let initial_state = root.join("state-initial");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::create_dir_all(&initial_state).unwrap();
    fs::write(
        source_root.join("src/helper.rs"),
        "pub fn helper() -> bool { true }\n",
    )
    .unwrap();
    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool { helper() }\n",
    )
    .unwrap();

    let initial =
        execute_materialization_pipeline(&request(&source_root, &initial_state, None, Vec::new()))
            .unwrap();
    let previous = manifest_from_response(&initial);

    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool {\n    helper()\n}\n",
    )
    .unwrap();
    let second_state = root.join("state-second");
    fs::create_dir_all(&second_state).unwrap();
    let response = execute_materialization_pipeline(&request(
        &source_root,
        &second_state,
        Some(previous),
        vec!["src/caller.rs".to_string()],
    ))
    .unwrap();

    assert_eq!(response.artifacts_reused, 1);
    assert_eq!(response.artifacts_rebuilt, 1);
    assert!(response.materialized_entries.contains_key("src/helper.rs"));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn missing_or_corrupt_unchanged_artifacts_rebuild_from_scanned_sources() {
    let root = unique_temp_dir("codebase-graph-artifact-rebuild");
    let source_root = root.join("repository");
    let initial_state = root.join("state-initial");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::create_dir_all(&initial_state).unwrap();
    fs::write(
        source_root.join("src/helper.rs"),
        "pub fn helper() -> bool { true }\n",
    )
    .unwrap();
    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool { helper() }\n",
    )
    .unwrap();

    let initial =
        execute_materialization_pipeline(&request(&source_root, &initial_state, None, Vec::new()))
            .unwrap();
    let previous = manifest_from_response(&initial);
    let artifact_root = root.join("artifacts");
    let helper_key = previous.files["src/helper.rs"]
        .artifact_key
        .as_ref()
        .unwrap()
        .clone();
    let helper_dir = artifact_root.join(&helper_key[..2]).join(&helper_key);
    fs::remove_dir_all(&helper_dir).unwrap();

    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool {\n    helper()\n}\n",
    )
    .unwrap();
    let rebuild_state = root.join("state-rebuild");
    fs::create_dir_all(&rebuild_state).unwrap();
    let response = execute_materialization_pipeline(&request(
        &source_root,
        &rebuild_state,
        Some(previous.clone()),
        Vec::new(),
    ))
    .unwrap();
    assert!(response.artifacts_rebuilt >= 2);

    let corrupt_key = response.materialized_entries["src/helper.rs"]
        .artifact_key
        .as_ref()
        .unwrap()
        .clone();
    let corrupt_path = artifact_root
        .join(&corrupt_key[..2])
        .join(&corrupt_key)
        .join("partition.json");
    fs::write(&corrupt_path, "{not-json").unwrap();
    let corrupt_identity = crate::storage::locks::path_identity(&corrupt_path).unwrap();
    let foreign_neighbor = corrupt_path.parent().unwrap().join("foreign-neighbor");
    fs::write(&foreign_neighbor, b"preserve foreign cache sibling").unwrap();
    let foreign_identity = crate::storage::locks::path_identity(&foreign_neighbor).unwrap();

    let corrupt_previous = manifest_from_response(&response);

    let corrupt_state = root.join("state-corrupt");
    fs::create_dir_all(&corrupt_state).unwrap();
    let corrupt_response = execute_materialization_pipeline(&request(
        &source_root,
        &corrupt_state,
        Some(corrupt_previous),
        Vec::new(),
    ))
    .unwrap();
    assert!(corrupt_response.artifacts_rebuilt >= 1);
    assert_eq!(fs::read(&corrupt_path).unwrap(), b"{not-json");
    assert_eq!(
        crate::storage::locks::path_identity(&corrupt_path).unwrap(),
        corrupt_identity
    );
    assert_eq!(
        fs::read(&foreign_neighbor).unwrap(),
        b"preserve foreign cache sibling"
    );
    assert_eq!(
        crate::storage::locks::path_identity(&foreign_neighbor).unwrap(),
        foreign_identity
    );
    assert!(corrupt_response
        .diagnostics
        .iter()
        .any(|message| message.contains("artifact cache publication conflict")));
    assert!(!fs::read_dir(corrupt_state.join("staging"))
        .unwrap()
        .filter_map(Result::ok)
        .any(|entry| entry
            .file_name()
            .to_string_lossy()
            .starts_with(".partition-fallback-")));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn cached_and_clean_builds_stage_identical_rows() {
    let root = unique_temp_dir("codebase-graph-artifact-determinism");
    let source_root = root.join("repository");
    let initial_state = root.join("state-initial");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::create_dir_all(&initial_state).unwrap();
    fs::write(
        source_root.join("src/helper.rs"),
        "pub fn helper() -> bool { true }\n",
    )
    .unwrap();
    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool { helper() }\n",
    )
    .unwrap();

    let initial =
        execute_materialization_pipeline(&request(&source_root, &initial_state, None, Vec::new()))
            .unwrap();
    let previous = manifest_from_response(&initial);

    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool {\n    helper()\n}\n",
    )
    .unwrap();
    let cached_state = root.join("state-cached");
    fs::create_dir_all(&cached_state).unwrap();
    let cached = execute_materialization_pipeline(&request(
        &source_root,
        &cached_state,
        Some(previous),
        vec!["src/caller.rs".to_string()],
    ))
    .unwrap();

    let clean_state = root.join("state-clean");
    fs::create_dir_all(&clean_state).unwrap();
    let clean =
        execute_materialization_pipeline(&request(&source_root, &clean_state, None, Vec::new()))
            .unwrap();

    assert_eq!(
        copy_statement_shapes(&cached.copy_statements),
        copy_statement_shapes(&clean.copy_statements)
    );
    assert_eq!(cached.materialized_entries, clean.materialized_entries);
    assert_eq!(cached.graph_build_digest, clean.graph_build_digest);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn deleted_files_are_excluded_from_materialized_entries() {
    let root = unique_temp_dir("codebase-graph-artifact-delete");
    let source_root = root.join("repository");
    let initial_state = root.join("state-initial");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::create_dir_all(&initial_state).unwrap();
    fs::write(
        source_root.join("src/helper.rs"),
        "pub fn helper() -> bool { true }\n",
    )
    .unwrap();
    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool { helper() }\n",
    )
    .unwrap();

    let initial =
        execute_materialization_pipeline(&request(&source_root, &initial_state, None, Vec::new()))
            .unwrap();
    let previous = manifest_from_response(&initial);

    fs::remove_file(source_root.join("src/helper.rs")).unwrap();
    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool { true }\n",
    )
    .unwrap();
    let delete_state = root.join("state-delete");
    fs::create_dir_all(&delete_state).unwrap();
    let response = execute_materialization_pipeline(&request(
        &source_root,
        &delete_state,
        Some(previous),
        Vec::new(),
    ))
    .unwrap();

    assert!(!response.materialized_entries.contains_key("src/helper.rs"));
    assert!(response.diff.deleted.contains(&"src/helper.rs".to_string()));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn graph_summary_counts_unique_ids_once() {
    let entries = BTreeMap::from([
        (
            "src/a.rs".to_string(),
            ManifestEntry {
                path: "src/a.rs".to_string(),
                content_hash: "a".to_string(),
                language: "rust".to_string(),
                partition_id: "a".to_string(),
                artifact_key: None,
                node_ids: vec!["node:shared".to_string(), "node:a".to_string()],
                edge_ids: vec!["edge:shared".to_string()],
                node_types: BTreeMap::new(),
                edge_types: BTreeMap::new(),
                node_count: 2,
                edge_count: 1,
                materialized_at: "unix:0".to_string(),
            },
        ),
        (
            "src/b.rs".to_string(),
            ManifestEntry {
                path: "src/b.rs".to_string(),
                content_hash: "b".to_string(),
                language: "rust".to_string(),
                partition_id: "b".to_string(),
                artifact_key: None,
                node_ids: vec!["node:shared".to_string(), "node:b".to_string()],
                edge_ids: vec!["edge:shared".to_string(), "edge:b".to_string()],
                node_types: BTreeMap::new(),
                edge_types: BTreeMap::new(),
                node_count: 2,
                edge_count: 2,
                materialized_at: "unix:0".to_string(),
            },
        ),
    ]);

    assert_eq!(unique_manifest_ids(&entries, |entry| &entry.node_ids), 3);
    assert_eq!(unique_manifest_ids(&entries, |entry| &entry.edge_ids), 2);
}

#[test]
fn digest_only_build_changes_can_reuse_all_raw_artifacts() {
    let root = unique_temp_dir("codebase-graph-artifact-digest-reuse");
    let source_root = root.join("repository");
    let initial_state = root.join("state-initial");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::create_dir_all(&initial_state).unwrap();
    fs::write(
        source_root.join("src/helper.rs"),
        "pub fn helper() -> bool { true }\n",
    )
    .unwrap();
    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool { helper() }\n",
    )
    .unwrap();

    let initial =
        execute_materialization_pipeline(&request(&source_root, &initial_state, None, Vec::new()))
            .unwrap();
    let mut previous = manifest_from_response(&initial);

    let second_state = root.join("state-second");
    fs::create_dir_all(&second_state).unwrap();
    let mut second_request = request(
        &source_root,
        &second_state,
        Some(previous.clone()),
        Vec::new(),
    );
    second_request.include_fts = true;
    let response = execute_materialization_pipeline(&second_request).unwrap();

    assert_eq!(response.artifacts_reused, 2);
    assert_eq!(response.artifacts_rebuilt, 0);

    previous.graph_build_digest = response.graph_build_digest.clone();
    let _ = fs::remove_dir_all(root);
}

#[test]
fn artifact_reuse_preserves_materialization_output() {
    let root = unique_temp_dir("codebase-graph-artifact-reuse");
    let source_root = root.join("repository");
    let initial_state = root.join("state-initial");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::create_dir_all(&initial_state).unwrap();
    fs::write(
        source_root.join("src/helper.rs"),
        "pub fn helper() -> bool { true }\n",
    )
    .unwrap();
    fs::write(
        source_root.join("src/caller.rs"),
        "pub fn caller() -> bool { helper() }\n",
    )
    .unwrap();

    let initial =
        execute_materialization_pipeline(&request(&source_root, &initial_state, None, Vec::new()))
            .unwrap();
    let previous = manifest_from_response(&initial);

    let reuse_state = root.join("state-reuse");
    fs::create_dir_all(&reuse_state).unwrap();
    let reused = execute_materialization_pipeline(&request(
        &source_root,
        &reuse_state,
        Some(previous),
        Vec::new(),
    ))
    .unwrap();

    assert_eq!(reused.artifacts_reused, 2);
    assert_eq!(reused.artifacts_rebuilt, 0);
    assert_eq!(initial.graph_build_digest, reused.graph_build_digest);
    assert_eq!(initial.edge_rows, reused.edge_rows);
    assert_eq!(initial.connector_rows, reused.connector_rows);

    let _ = fs::remove_dir_all(root);
}

fn request(
    source_root: &Path,
    state_root: &Path,
    previous_manifest: Option<NativeManifest>,
    candidate_paths: Vec<String>,
) -> NativeSyntaxMaterializationRequest {
    NativeSyntaxMaterializationRequest {
        source_root: source_root.to_string_lossy().into_owned(),
        repository_label: "execution-test".to_string(),
        mode: "changed".to_string(),
        parser_version: "test".to_string(),
        manifest_schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        ontology_schema: OntologySchema::default(),
        previous_manifest,
        profiles: Vec::new(),
        excluded_parts: Vec::new(),
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        ignore_patterns: Vec::new(),
        candidate_paths,
        artifact_root: state_root
            .parent()
            .unwrap_or(state_root)
            .join("artifacts")
            .to_string_lossy()
            .into_owned(),
        db_path: state_root.join("graph.ldb").to_string_lossy().into_owned(),
        include_fts: false,
        schema_statements: Vec::new(),
        staging_dir: state_root.join("staging").to_string_lossy().into_owned(),
        atomic_rebuild: false,
        strict: true,
        parallel: false,
        spill_chunk_mib: 32,
        max_parallelism: 2,
        progress: false,
    }
}

fn manifest_from_response(response: &NativeSyntaxMaterializationResponse) -> NativeManifest {
    NativeManifest {
        schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        parser_version: "test".to_string(),
        graph_build_digest: response.graph_build_digest.clone(),
        search_backend: response.search_backend.clone(),
        files: response.materialized_entries.clone(),
    }
}

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("{prefix}-{nonce}"))
}

fn copy_statement_shapes(statements: &[String]) -> Vec<String> {
    statements
        .iter()
        .map(|statement| {
            statement
                .split(" FROM ")
                .next()
                .unwrap_or(statement)
                .to_string()
        })
        .collect()
}

#[test]
fn spill_chunk_conversion_checks_platform_overflow() {
    assert_eq!(limits::spill_bytes(1).unwrap(), 1024 * 1024);
    assert!(limits::spill_bytes(u64::MAX).is_err());
}

#[test]
fn planned_key_reports_missing_manifest_path() {
    assert!(load::planned_key(&BTreeMap::new(), "lost.py")
        .unwrap_err()
        .to_string()
        .contains("lost.py"));
}

#[test]
fn write_metrics_are_empty_until_database_loading() {
    let m = metrics::Metrics::default();
    assert!(m.backend.is_none());
    assert!(m.search.is_none());
    assert_eq!((m.spill, m.database), (0, 0));
}

#[test]
fn progress_keeps_only_the_last_frame_for_each_phase() {
    let mut progress = progress::Progress::default();
    progress.report("parsed", 0, 2, "a");
    progress.report("parsed", 1, 2, "b");
    progress.report("staged", 0, 2, "a");
    assert_eq!(progress.0.len(), 2);
    assert_eq!(progress.0["parsed"].current, 2);
    assert_eq!(progress.0["parsed"].path.as_deref(), Some("b"));
}

#[test]
fn transient_slots_are_reserved_empty_for_every_path() {
    let slots = collect::slots(3).unwrap();
    assert_eq!(slots.len(), 3);
    assert!(slots.iter().all(Option::is_none));
}

#[test]
fn staged_entries_start_empty() {
    let entries = staged::Entries::default();
    assert!(entries.rebuilt.is_empty());
    assert!(entries.materialized.is_empty());
    assert_eq!(entries.seconds, 0.0);
}
