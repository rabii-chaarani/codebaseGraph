use super::*;
use crate::artifact_store::ArtifactStore;
use crate::protocol::{
    NativeManifest, NativeSyntaxMaterializationRequest, OntologySchema,
    MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
};
use std::collections::BTreeMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn execution_plan_uses_scanned_source_after_repository_is_removed() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("codebase-graph-scanned-source-{nonce}"));
    let source_root = root.join("repository");
    let state_root = root.join("state");
    fs::create_dir_all(source_root.join("src")).expect("source directory should be created");
    fs::create_dir_all(&state_root).expect("state directory should be created");
    fs::write(
        source_root.join("src/lib.rs"),
        "pub fn scanned_source() -> bool { true }\n",
    )
    .expect("source file should be written");

    let request = NativeSyntaxMaterializationRequest {
        source_root: source_root.to_string_lossy().into_owned(),
        repository_label: "scanned-source".to_string(),
        mode: "full".to_string(),
        parser_version: "test".to_string(),
        manifest_schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        ontology_schema: OntologySchema::default(),
        previous_manifest: None,
        profiles: Vec::new(),
        excluded_parts: Vec::new(),
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        ignore_patterns: Vec::new(),
        candidate_paths: Vec::new(),
        artifact_root: state_root.join("artifacts").to_string_lossy().into_owned(),
        db_path: state_root.join("graph").to_string_lossy().into_owned(),
        include_fts: false,
        schema_statements: Vec::new(),
        staging_dir: state_root.join("staging").to_string_lossy().into_owned(),
        atomic_rebuild: false,
        strict: true,
        parallel: false,
        spill_chunk_mib: 32,
        max_parallelism: 2,
        progress: false,
    };
    let scan = crate::scan::scan_sources(&request).expect("scan should succeed");
    let rebuild_paths = scan.diff.rebuild_paths();
    let artifact_store = ArtifactStore::new(request.resolved_artifact_root());

    fs::remove_dir_all(&source_root).expect("source repository should be removed");

    let mut plan = Vec::new();
    build_execution_plan(&scan, &rebuild_paths, &artifact_store, |_, result| {
        plan.push(result);
        Ok(())
    })
    .expect("planning should use the scanned source payload");
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[0].partition.entry.path, "src/lib.rs");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn parallelism_is_capped_by_the_configured_worker_pool() {
    let mut request: NativeSyntaxMaterializationRequest = serde_json::from_str(
        r#"{
            "source_root":".","repository_label":"repo","mode":"full",
            "parser_version":"test","manifest_schema_version":1,
            "ontology":"code_ontology_v1","profiles":[],"excluded_parts":[],
            "artifact_root":"artifacts","db_path":"graph","include_fts":false,
            "staging_dir":"staging","parallel":true,"max_parallelism":2
        }"#,
    )
    .unwrap();

    assert_eq!(resolved_worker_count(&request, 100), 2);
    assert_eq!(resolved_worker_count(&request, 1), 1);
    assert_eq!(resolved_worker_count(&request, 0), 0);
    request.parallel = false;
    assert_eq!(resolved_worker_count(&request, 100), 1);
}

#[test]
fn bounded_worker_pool_delivers_results_in_path_order() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("codebase-graph-worker-order-{nonce}"));
    let source_root = root.join("repository");
    let state_root = root.join("state");
    fs::create_dir_all(source_root.join("src")).unwrap();
    for name in ["d", "b", "a", "c"] {
        fs::write(
            source_root.join(format!("src/{name}.rs")),
            format!("pub fn {name}() {{}}\n"),
        )
        .unwrap();
    }
    let request: NativeSyntaxMaterializationRequest = serde_json::from_value(serde_json::json!({
        "source_root": source_root,
        "repository_label": "worker-order",
        "mode": "full",
        "parser_version": "test",
        "manifest_schema_version": 1,
        "ontology": "code_ontology_v1",
        "profiles": [],
        "excluded_parts": [],
        "artifact_root": state_root.join("artifacts"),
        "db_path": state_root.join("graph"),
        "include_fts": false,
        "staging_dir": state_root.join("staging"),
        "parallel": true,
        "max_parallelism": 2
    }))
    .unwrap();
    let scan = crate::scan::scan_sources(&request).unwrap();
    let paths = scan.diff.rebuild_paths();
    let artifact_store = ArtifactStore::new(request.resolved_artifact_root());
    let mut delivered = Vec::new();

    let stats = build_execution_plan(&scan, &paths, &artifact_store, |index, result| {
        assert_eq!(index, delivered.len());
        delivered.push(result.partition.entry.path);
        Ok(())
    })
    .unwrap();

    assert_eq!(
        delivered,
        vec!["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"]
    );
    assert!(stats.high_water_bytes > 0);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn prior_manifest_schema_forces_rebuild_even_when_artifact_key_matches() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("codebase-graph-v4-rebuild-{nonce}"));
    let source_root = root.join("repository");
    let state_root = root.join("state");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::write(source_root.join("src/lib.rs"), "pub fn versioned() {}\n").unwrap();
    let mut request: NativeSyntaxMaterializationRequest =
        serde_json::from_value(serde_json::json!({
            "source_root": source_root,
            "repository_label": "v4-rebuild",
            "mode": "changed",
            "parser_version": "test",
            "manifest_schema_version": MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
            "ontology": "code_ontology_v1",
            "profiles": [],
            "excluded_parts": [],
            "artifact_root": state_root.join("artifacts"),
            "db_path": state_root.join("graph"),
            "include_fts": false,
            "staging_dir": state_root.join("first-staging"),
            "parallel": false
        }))
        .unwrap();
    let initial_scan = crate::scan::scan_sources(&request).unwrap();
    let initial_paths = initial_scan.diff.rebuild_paths();
    let artifact_store = ArtifactStore::new(request.resolved_artifact_root());
    let mut stored_entry = None;
    build_execution_plan(
        &initial_scan,
        &initial_paths,
        &artifact_store,
        |_, result| {
            assert!(!result.reused_artifact);
            stored_entry = Some(result.partition.entry);
            Ok(())
        },
    )
    .unwrap();
    let stored_entry = stored_entry.unwrap();
    request.previous_manifest = Some(NativeManifest {
        schema_version: MATERIALIZATION_MANIFEST_SCHEMA_VERSION - 1,
        ontology: request.ontology.clone(),
        parser_version: request.parser_version.clone(),
        graph_build_digest: Some(request.graph_build_compatibility_digest().unwrap()),
        search_backend: None,
        files: BTreeMap::from([("src/lib.rs".to_string(), stored_entry)]),
    });
    request.staging_dir = state_root
        .join("upgrade-staging")
        .to_string_lossy()
        .into_owned();

    let upgrade_scan = crate::scan::scan_sources(&request).unwrap();
    assert!(upgrade_scan.diff.force_rebuild);
    let mut reused = None;
    build_execution_plan(
        &upgrade_scan,
        &upgrade_scan.diff.rebuild_paths(),
        &artifact_store,
        |_, result| {
            reused = Some(result.reused_artifact);
            Ok(())
        },
    )
    .unwrap();

    assert_eq!(reused, Some(false));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn worker_limit_handles_empty_and_disabled_pools() {
    assert_eq!(worker_limit(true, 8, 0), 0);
    assert_eq!(worker_limit(true, 0, 2), 1);
    assert_eq!(worker_limit(false, 8, 2), 1);
}

#[test]
fn partition_budget_saturates_at_the_stream_buffer() {
    assert_eq!(
        memory::partition_working_bytes(0, 0),
        ARTIFACT_STREAM_WORKING_BYTES
    );
    assert_eq!(memory::partition_working_bytes(u64::MAX - 1, 1), u64::MAX);
}

#[test]
fn snapshot_lookup_reports_the_missing_path() {
    let profiles = Vec::new();
    assert!(resolve::find_profile(&profiles, "python", "lost.py")
        .unwrap_err()
        .to_string()
        .contains("lost.py"));
}

#[test]
fn result_window_rejects_overwriting_an_unconsumed_slot() {
    let mut slots = window::reserve(2).unwrap();
    let error = || NativeError::InvalidInput("first".into());
    window::insert(&mut slots, (0, Err(error()))).unwrap();
    assert!(window::insert(&mut slots, (2, Err(error()))).is_err());
}
