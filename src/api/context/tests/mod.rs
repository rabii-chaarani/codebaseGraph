use super::{
    bind_repo_selector, read_install_config, resolve_runtime, GraphRefreshBackend,
    GraphRefreshPolicy, RepoPaths, RepositoryIdentity, DEFAULT_MAX_PARALLELISM,
    DEFAULT_RECONCILE_INTERVAL_MS, DEFAULT_SPILL_CHUNK_MIB,
};
use crate::api::contracts::RepoSelector;
use crate::storage::atomic::write_json_atomically;
use crate::storage::direct::{DirectPublishJournal, DirectPublishPhase};
use crate::storage::layout::direct::DirectLayout;
use crate::storage::locks::{try_open_locked, LockMode};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(prefix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    ))
}

#[test]
fn dc_direct_runtime_run_presence_defers_collection_without_touching_outputs() {
    let root = unique_temp_dir("direct-run-presence");
    assert_eq!(super::runtime::direct_run_presence(&root), (false, 0));
    let runs = root.join("direct-runs");
    fs::create_dir_all(&runs).unwrap();
    assert_eq!(super::runtime::direct_run_presence(&root), (false, 0));
    let run = runs.join("unknown-producer");
    fs::create_dir(&run).unwrap();
    let leaf = run.join("output.csv");
    fs::write(&leaf, b"caller-owned").unwrap();
    assert_eq!(super::runtime::direct_run_presence(&root), (true, 1));
    assert_eq!(fs::read(&leaf).unwrap(), b"caller-owned");
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn dc_direct_runtime_run_presence_preserves_foreign_symlink() {
    let root = unique_temp_dir("direct-run-presence-symlink");
    fs::create_dir_all(&root).unwrap();
    let foreign = root.join("foreign");
    fs::create_dir(&foreign).unwrap();
    fs::write(foreign.join("sentinel"), b"untouched").unwrap();
    std::os::unix::fs::symlink(&foreign, root.join("direct-runs")).unwrap();
    assert_eq!(super::runtime::direct_run_presence(&root), (true, 0));
    assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"untouched");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn graph_paths_are_deterministic() {
    let paths = RepoPaths::derive(&std::path::PathBuf::from("/tmp/demo"));
    assert_eq!(paths.repo_name, "demo");
    assert_eq!(
        paths.state_dir,
        std::path::PathBuf::from("/tmp/demo/.codebaseGraph")
    );
    assert!(paths.db_path.to_string_lossy().ends_with("demo_graph.ldb"));
    assert_eq!(
        paths.manifest_path,
        std::path::PathBuf::from("/tmp/demo/.codebaseGraph/manifest.json")
    );
    assert_eq!(
        paths.config_path,
        std::path::PathBuf::from("/tmp/demo/.codebaseGraph/config.json")
    );
}

#[test]
fn resolve_runtime_selects_configured_graph_and_manifest_paths() {
    let root = unique_temp_dir("codebase-graph-api-runtime");
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).expect("state directory should be created");
    let graph_path = state.join("configured.ldb");
    let manifest_path = state.join("configured-manifest.json");
    fs::write(
        state.join("config.json"),
        serde_json::to_vec(&serde_json::json!({
            "database_path": graph_path,
            "manifest_path": manifest_path,
        }))
        .expect("config should serialize"),
    )
    .expect("config should be written");

    let runtime = resolve_runtime(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    })
    .expect("runtime should resolve");

    assert_eq!(
        runtime.repo_root,
        root.canonicalize().expect("root should canonicalize")
    );
    assert_eq!(runtime.db_path, graph_path);
    assert_eq!(runtime.manifest_path, manifest_path);
    assert_eq!(runtime.storage_format(), "direct");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn bind_repo_selector_uses_config_root_before_cwd_discovery() {
    let root = unique_temp_dir("codebase-graph-bind-config-root");
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    let config_path = state.join("config.json");
    fs::write(
        &config_path,
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 3,
            "repo_root": root,
            "refresh": {"reconcile_interval_ms": 100}
        }))
        .unwrap(),
    )
    .unwrap();

    let bound = bind_repo_selector(&RepoSelector {
        repo_root: None,
        config_path: Some(config_path.clone()),
        db_path: None,
        manifest_path: None,
    })
    .unwrap();

    assert_eq!(bound.repo_root, Some(root.canonicalize().unwrap()));
    assert_eq!(bound.config_path, Some(config_path.canonicalize().unwrap()));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn bind_repo_selector_rejects_managed_root_config_mismatch() {
    let root = unique_temp_dir("codebase-graph-bind-explicit-root");
    let configured_root = unique_temp_dir("codebase-graph-bind-configured-root");
    fs::create_dir_all(root.join(".codebaseGraph")).unwrap();
    fs::create_dir_all(&configured_root).unwrap();
    let config_path = root.join(".codebaseGraph/config.json");
    fs::write(
        &config_path,
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 3,
            "repo_root": configured_root
        }))
        .unwrap(),
    )
    .unwrap();

    let error = bind_repo_selector(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: Some(config_path),
        db_path: None,
        manifest_path: None,
    })
    .unwrap_err();
    assert!(error.contains("conflicts with install config root"));
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(configured_root);
}

#[test]
fn bind_repo_selector_does_not_treat_arbitrary_config_parent_as_repository() {
    let config_dir = unique_temp_dir("codebase-graph-bind-custom-config");
    fs::create_dir_all(&config_dir).unwrap();
    let config_path = config_dir.join("config.json");
    fs::write(&config_path, br#"{"schema_version":3}"#).unwrap();

    let bound = bind_repo_selector(&RepoSelector {
        repo_root: None,
        config_path: Some(config_path),
        db_path: None,
        manifest_path: None,
    })
    .unwrap();
    assert_ne!(bound.repo_root, Some(PathBuf::from("/")));
    let _ = fs::remove_dir_all(config_dir);
}

#[test]
fn repository_identity_rejects_storage_root_rebind() {
    let root = unique_temp_dir("codebase-graph-identity");
    let storage_one = root.join("storage-one");
    let storage_two = root.join("storage-two");
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    fs::create_dir_all(&storage_one).unwrap();
    fs::create_dir_all(&storage_two).unwrap();
    let config_path = state.join("config.json");
    let write_config = |storage: &Path| {
        fs::write(
            &config_path,
            serde_json::to_vec(&serde_json::json!({
                "schema_version": 3,
                "repo_root": root,
                "storage_root": storage
            }))
            .unwrap(),
        )
        .unwrap();
    };
    write_config(&storage_one);
    let identity = RepositoryIdentity::capture(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: Some(config_path.clone()),
        db_path: None,
        manifest_path: None,
    })
    .unwrap();
    write_config(&storage_two);
    let error = identity.validate().unwrap_err();
    assert!(error.contains("storage root changed"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn bind_repo_selector_preserves_explicit_direct_path_spelling() {
    let root = unique_temp_dir("codebase-graph-bind-paths");
    fs::create_dir_all(&root).unwrap();
    let bound = bind_repo_selector(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: Some(root.join("missing/../graph.ldb")),
        manifest_path: Some(root.join("missing/../manifest.json")),
    })
    .unwrap();
    assert_eq!(bound.db_path, Some(root.join("missing/../graph.ldb")));
    assert_eq!(
        bound.manifest_path,
        Some(root.join("missing/../manifest.json"))
    );
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn resolve_identity_path_resolves_symlink_parent_before_missing_suffix() {
    use std::os::unix::fs::symlink;

    let root = unique_temp_dir("codebase-graph-bind-symlink");
    let real = root.join("real");
    fs::create_dir_all(real.join("sub")).unwrap();
    symlink(real.join("sub"), root.join("link")).unwrap();
    let resolved = super::resolve_identity_path(&root.join("link/../missing.ldb"), None).unwrap();
    assert_eq!(resolved, real.canonicalize().unwrap().join("missing.ldb"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn repository_identity_rejects_config_direct_path_rebind() {
    let root = unique_temp_dir("codebase-graph-identity-direct");
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    let config_path = state.join("config.json");
    let write_config = |database_path: &str| {
        fs::write(
            &config_path,
            serde_json::to_vec(&serde_json::json!({
                "database_path": database_path,
                "manifest_path": "manifest.json"
            }))
            .unwrap(),
        )
        .unwrap();
    };
    write_config("database-a.ldb");
    let identity = RepositoryIdentity::capture(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: Some(config_path.clone()),
        db_path: None,
        manifest_path: None,
    })
    .unwrap();
    write_config("database-b.ldb");
    let error = identity.validate().unwrap_err();
    assert!(error.contains("repository identity changed"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn resolve_runtime_prefers_explicit_graph_and_manifest_paths() {
    let root = unique_temp_dir("codebase-graph-api-runtime-explicit");
    fs::create_dir_all(&root).expect("repository should be created");
    let graph_path = root.join("explicit.ldb");
    let manifest_path = root.join("explicit-manifest.json");

    let runtime = resolve_runtime(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: Some(graph_path.clone()),
        manifest_path: Some(manifest_path.clone()),
    })
    .expect("runtime should resolve");

    assert_eq!(runtime.db_path, graph_path);
    assert_eq!(runtime.manifest_path, manifest_path);
    assert_eq!(runtime.storage_format(), "direct");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn explicit_direct_path_uses_the_configured_other_path() {
    let root = unique_temp_dir("codebase-graph-api-runtime-partial-override");
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    let state = state.canonicalize().unwrap();
    let repo_root = state.parent().unwrap().to_path_buf();
    fs::write(
        state.join("config.json"),
        json!({
            "schema_version": 3,
            "repo_root": repo_root,
            "database_path": "configured.ldb",
            "manifest_path": "configured-manifest.json"
        })
        .to_string(),
    )
    .unwrap();

    let explicit_db = state.join("explicit.ldb");
    let explicit_manifest = state.join("explicit-manifest.json");

    let use_explicit_db = resolve_runtime(&RepoSelector {
        repo_root: Some(repo_root.clone()),
        db_path: Some(explicit_db.clone()),
        ..RepoSelector::default()
    })
    .unwrap();
    assert_eq!(use_explicit_db.storage_format(), "direct");
    assert_eq!(use_explicit_db.db_path, explicit_db);
    assert_eq!(
        use_explicit_db.manifest_path,
        state.join("configured-manifest.json")
    );

    let use_explicit_manifest = resolve_runtime(&RepoSelector {
        repo_root: Some(repo_root),
        manifest_path: Some(explicit_manifest.clone()),
        ..RepoSelector::default()
    })
    .unwrap();
    assert_eq!(use_explicit_manifest.storage_format(), "direct");
    assert_eq!(use_explicit_manifest.db_path, state.join("configured.ldb"));
    assert_eq!(use_explicit_manifest.manifest_path, explicit_manifest);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dc_epoch_optional_managed_cleanup_keeps_runtime_readable_and_pending() {
    use crate::storage::layout::managed::ManagedLayout;
    use crate::storage::locks::path_identity;
    use crate::storage::managed::ManagedStore;
    use {
        crate::storage::maintenance::lifecycle::ownership::tests::break_epoch_control,
        crate::storage::maintenance::lifecycle::ownership::tests::EpochControlFault,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    };
    for fault in [
        EpochControlFault::Corrupt,
        EpochControlFault::Unwritable,
        EpochControlFault::Exhausted,
    ] {
        let root = unique_temp_dir("epoch-managed-runtime");
        fs::create_dir_all(root.join(".codebaseGraph")).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let layout = ManagedLayout::new(root.join("storage"));
        let store = ManagedStore::new(layout.clone());
        let publish = |bytes: &[u8]| {
            let mut session = store.begin_write().unwrap();
            fs::write(session.candidate_db_path(), bytes).unwrap();
            fs::write(session.candidate_manifest_path(), b"{}").unwrap();
            let id = session
                .publish_with_stats(&crate::protocol::GraphSummary {
                    node_count: 0,
                    edge_count: 0,
                })
                .unwrap();
            session.finish();
            id
        };
        let old = publish(b"old committed graph");
        let retained = store.open_read().unwrap();
        let active = publish(b"current committed graph");
        let old_path = layout.generation(&old).unwrap().db_path();
        let old_identity = path_identity(&old_path).unwrap();
        write_json_atomically(
            &root.join(".codebaseGraph/config.json"),
            &json!({
                "schema_version": 2, "repo_root": root, "storage_root": layout.storage_root()
            }),
        )
        .unwrap();
        let domain = ReferenceDomain::managed(&layout).unwrap();
        let epoch = domain.artifact_root().join(".reference-epoch");
        let permissions = fs::metadata(&epoch).unwrap().permissions();
        break_epoch_control(&domain, fault);
        let epoch_before = fs::read(&epoch).unwrap();
        let runtime = resolve_runtime(&RepoSelector {
            repo_root: Some(root.clone()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            runtime.active_generation.as_deref(),
            Some(active.as_str()),
            "{fault:?}"
        );
        assert_eq!(
            fs::read(&runtime.db_path).unwrap(),
            b"current committed graph"
        );
        assert!(runtime.cleanup_pending, "{fault:?}");
        assert_eq!(runtime.pending_runs, 0);
        assert_eq!(
            fs::read(&epoch).unwrap(),
            epoch_before,
            "optional pending diagnostic repaired or advanced {fault:?}"
        );
        assert_eq!(path_identity(&old_path).unwrap(), old_identity);
        drop(runtime);
        drop(retained);
        assert_eq!(path_identity(&old_path).unwrap(), old_identity);
        fs::set_permissions(epoch, permissions).unwrap();
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn dc_epoch_optional_direct_cleanup_keeps_both_runtime_selectors_readable_and_pending() {
    use crate::storage::direct::DirectStore;
    use crate::storage::locks::path_identity;
    use {
        crate::storage::maintenance::lifecycle::ownership::tests::break_epoch_control,
        crate::storage::maintenance::lifecycle::ownership::tests::EpochControlFault,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    };
    for configured in [false, true] {
        for fault in [
            EpochControlFault::Corrupt,
            EpochControlFault::Unwritable,
            EpochControlFault::Exhausted,
        ] {
            let root = unique_temp_dir("epoch-direct-runtime");
            fs::create_dir_all(root.join(".codebaseGraph")).unwrap();
            let root = fs::canonicalize(root).unwrap();
            let layout = DirectLayout::new(
                root.join("direct/graph.ldb"),
                root.join("direct/manifest.json"),
            );
            let store = DirectStore::new(layout.clone()).unwrap();
            let mut writer = store.begin_write().unwrap();
            fs::write(writer.db_candidate_path(), b"committed graph").unwrap();
            fs::write(writer.manifest_candidate_path(), b"{}").unwrap();
            writer.publish().unwrap();
            writer.finish();
            fs::write(layout.db_candidate_path(), b"unpublished residue").unwrap();
            let residue = path_identity(&layout.db_candidate_path()).unwrap();
            let selector =
                if configured {
                    write_json_atomically(&root.join(".codebaseGraph/config.json"), &json!({
                    "repo_root": root,
                    "database_path": layout.db_path(), "manifest_path": layout.manifest_path()
                })).unwrap();
                    RepoSelector {
                        repo_root: Some(root.clone()),
                        ..Default::default()
                    }
                } else {
                    RepoSelector {
                        repo_root: Some(root.clone()),
                        db_path: Some(layout.db_path().to_owned()),
                        manifest_path: Some(layout.manifest_path().to_owned()),
                        ..Default::default()
                    }
                };
            let domain = ReferenceDomain::direct(&layout).unwrap();
            let epoch = domain.artifact_root().join(".reference-epoch");
            let permissions = fs::metadata(&epoch).unwrap().permissions();
            break_epoch_control(&domain, fault);
            let runtime = resolve_runtime(&selector).unwrap();
            assert!(runtime.direct_read.is_some());
            assert_eq!(fs::read(&runtime.db_path).unwrap(), b"committed graph");
            assert!(
                runtime.cleanup_pending,
                "configured={configured}, fault={fault:?}"
            );
            assert_eq!(runtime.pending_runs, 0, "candidate residue is not a run");
            assert_eq!(path_identity(&layout.db_candidate_path()).unwrap(), residue);
            drop(runtime);
            fs::set_permissions(epoch, permissions).unwrap();
            fs::remove_dir_all(root).unwrap();
        }
    }
}

#[test]
fn resolve_runtime_recovers_direct_pair_before_returning_read_lease() {
    let root = unique_temp_dir("codebase-graph-api-runtime-direct-recovery");
    fs::create_dir_all(&root).expect("repository should be created");
    let db_path = root.join("graph.ldb");
    let manifest_path = root.join("manifest.json");
    let layout = DirectLayout::new(&db_path, &manifest_path);
    let db_v2 = b"database-v2";
    let manifest_v2 = b"{\"version\":2}\n";
    fs::write(&db_path, db_v2).unwrap();
    fs::write(&manifest_path, "{\"version\":1}\n").unwrap();
    fs::write(layout.manifest_candidate_path(), manifest_v2).unwrap();
    write_json_atomically(
        &layout.journal_path(),
        &DirectPublishJournal {
            phase: DirectPublishPhase::DatabasePromoted,
            db_path: db_path.clone(),
            db_candidate_path: layout.db_candidate_path(),
            manifest_path: manifest_path.clone(),
            manifest_candidate_path: layout.manifest_candidate_path(),
            db_sha256: sha256(db_v2),
            manifest_sha256: sha256(manifest_v2),
            sidecar_sha256: BTreeMap::new(),
        },
    )
    .unwrap();

    let runtime = resolve_runtime(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: Some(db_path),
        manifest_path: Some(manifest_path.clone()),
    })
    .expect("direct runtime should recover before resolving");

    assert_eq!(fs::read(&manifest_path).unwrap(), manifest_v2);
    assert!(!layout.journal_path().exists());
    assert!(runtime.direct_read.is_some());
    assert!(
        try_open_locked(layout.writer_lock_path(), LockMode::Exclusive)
            .unwrap()
            .is_none()
    );
    drop(runtime);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn direct_recovery_restores_real_graph_and_search_after_sidecar_rename() {
    use crate::api::{
        CodebaseGraphApi, MaterializationRequest, OperationRequest, OutputFormat, QueryRequest,
        SearchRequest,
    };
    use crate::storage::direct::{
        faults::{arm, Point},
        DirectStore,
    };
    use crate::storage::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES;

    let root = unique_temp_dir("drreal");
    fs::create_dir_all(root.join("src")).unwrap();
    let source_path = root.join("src/lib.rs");
    let layout = DirectLayout::new(root.join("db/g.ldb"), root.join("manifest/m.json"));
    let staged = DirectLayout::new(root.join("stage/g.ldb"), root.join("stage/m.json"));
    let selector = |layout: &DirectLayout| RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: Some(layout.db_path().to_path_buf()),
        manifest_path: Some(layout.manifest_path().to_path_buf()),
    };
    for (output, name) in [(&layout, "previous_symbol"), (&staged, "recovered_symbol")] {
        fs::write(
            &source_path,
            format!("pub fn {name}() -> bool {{ true }}\n"),
        )
        .unwrap();
        CodebaseGraphApi::new()
            .execute_operation(&OperationRequest::Materialize(MaterializationRequest {
                repo: selector(output),
                native_request_path: None,
                source_root: None,
                mode: "full".into(),
                include_fts: true,
                use_git: false,
                git_diff: false,
                git_base: None,
                include_patterns: vec![],
                exclude_patterns: vec![],
                candidate_paths: vec![],
                parallel: false,
                spill_chunk_mib: None,
                max_parallelism: None,
                progress: false,
                output_format: OutputFormat::Typed,
            }))
            .unwrap();
    }
    let expected_manifest = fs::read(staged.manifest_path()).unwrap();
    let manifest: crate::protocol::NativeManifest =
        serde_json::from_slice(&expected_manifest).unwrap();
    assert!(!manifest.files.is_empty());
    let expected_db = sha256(&fs::read(staged.db_path()).unwrap());
    let source_before = fs::read(&source_path).unwrap();
    let store = DirectStore::new(layout.clone()).unwrap();
    let mut session = store.begin_write().unwrap();
    fs::copy(staged.db_path(), session.db_candidate_path()).unwrap();
    fs::copy(staged.manifest_path(), session.manifest_candidate_path()).unwrap();
    let mut expected_sidecars = BTreeMap::new();
    for suffix in DIRECT_DB_SIDECAR_SUFFIXES {
        let from = PathBuf::from(format!("{}.{suffix}", staged.db_path().display()));
        if from.exists() {
            expected_sidecars.insert(*suffix, sha256(&fs::read(&from).unwrap()));
            fs::copy(
                from,
                format!("{}.{suffix}", session.db_candidate_path().display()),
            )
            .unwrap();
        }
    }
    assert!(expected_sidecars.contains_key("search.lexicon.bin"));
    let fault = arm(Point::AfterCandidateRename(PathBuf::from(format!(
        "{}.search.lexicon.bin",
        layout.db_path().display()
    ))));
    assert!(session
        .publish()
        .unwrap_err()
        .to_string()
        .contains("injected Direct"));
    drop(fault);
    drop(session);
    let interrupted: DirectPublishJournal =
        serde_json::from_slice(&fs::read(layout.journal_path()).unwrap()).unwrap();
    assert_eq!(interrupted.phase, DirectPublishPhase::Prepared);
    for _ in 0..3 {
        let runtime = resolve_runtime(&selector(&layout)).unwrap();
        assert!(runtime.direct_read.is_some());
        assert_eq!(fs::read(layout.manifest_path()).unwrap(), expected_manifest);
        assert_eq!(sha256(&fs::read(layout.db_path()).unwrap()), expected_db);
        for (suffix, expected) in &expected_sidecars {
            assert_eq!(
                &sha256(&fs::read(format!("{}.{suffix}", layout.db_path().display())).unwrap()),
                expected
            );
        }
        assert!(!layout.journal_path().exists());
        drop(runtime);
    }
    let query = CodebaseGraphApi::new()
        .execute_operation(&OperationRequest::Query(QueryRequest {
            repo: selector(&layout),
            statement: "MATCH (n) RETURN count(n) AS total_nodes LIMIT 1".into(),
            parameters: json!({}),
            limit: 1,
            output_format: OutputFormat::Typed,
        }))
        .unwrap();
    assert!(query.payload["rows"][0][0].as_u64().unwrap() > 0);
    let search = CodebaseGraphApi::new()
        .execute_operation(&OperationRequest::Search(SearchRequest {
            repo: selector(&layout),
            query: "recovered_symbol".into(),
            layer: "semantic".into(),
            profile: "brief".into(),
            limit: 3,
            budget: 0,
            context_limit: 0,
            max_depth: None,
            detail: "slim".into(),
            output_format: OutputFormat::Typed,
        }))
        .unwrap();
    assert!(search.payload["results"]
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row["label"] == "recovered_symbol"));
    assert_eq!(fs::read(source_path).unwrap(), source_before);
    fs::remove_dir_all(root).unwrap();
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn resolve_runtime_reads_managed_v2_active_generation() {
    let root = unique_temp_dir("codebase-graph-api-runtime-managed");
    let state = root.join(".codebaseGraph");
    let storage = state.join("storage");
    let generation = storage.join("generations").join("gen-demo");
    fs::create_dir_all(&generation).unwrap();
    fs::write(generation.join("READY"), "ready\n").unwrap();
    fs::write(generation.join("graph.ldb"), b"db-demo").unwrap();
    fs::write(generation.join("manifest.json"), "{}\n").unwrap();
    fs::write(
        generation.join("metadata.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 2,
            "generation_id": "demo",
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
        state.join("storage").join("active.json"),
        serde_json::to_vec(&serde_json::json!({
            "generation_id": "demo",
            "published_at": "unix:0",
        }))
        .unwrap(),
    )
    .unwrap();

    let runtime = resolve_runtime(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    })
    .unwrap();

    assert_eq!(runtime.storage_format(), "managed_v2");
    assert_eq!(runtime.active_generation.as_deref(), Some("demo"));
    assert_eq!(runtime.db_path, generation.join("graph.ldb"));
    assert_eq!(runtime.manifest_path, generation.join("manifest.json"));

    fs::write(
        state.join("config.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_version": 3,
            "repo_root": root,
            "storage_root": storage,
        }))
        .unwrap(),
    )
    .unwrap();
    let _scope = crate::api::graph_read::session::enter(Default::default());
    let schema_v3_runtime = resolve_runtime(&RepoSelector {
        repo_root: Some(root.clone()),
        config_path: None,
        db_path: None,
        manifest_path: None,
    })
    .expect("schema-v3 managed runtime should resolve");
    assert_eq!(schema_v3_runtime.storage_format(), "managed_v2");
    assert_eq!(schema_v3_runtime.active_generation.as_deref(), Some("demo"));
    let lock = storage.join("state.lock");
    assert!(try_open_locked(&lock, LockMode::Exclusive)
        .unwrap()
        .is_none());
    drop(schema_v3_runtime);
    assert!(try_open_locked(&lock, LockMode::Exclusive)
        .unwrap()
        .is_some());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn install_config_deserializes_partial_mcp_defaults() {
    let root = unique_temp_dir("codebase-graph-api-config-defaults");
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    fs::write(
        state.join("config.json"),
        serde_json::to_vec(&json!({
            "schema_version": 2,
            "repo_root": root,
            "mcp": {},
            "materialization": {
                "semantic_enrichment": true,
                "semantic_provider_mode": "remote",
                "worker_memory_mib": 0,
                "rust_memory_mib": 0
            },
        }))
        .unwrap(),
    )
    .unwrap();

    let config = read_install_config(&state.join("config.json")).unwrap();
    let mcp = config.mcp.expect("mcp config should deserialize");
    assert_eq!(mcp.server_name, "");
    assert!(mcp.command.is_empty());
    assert_eq!(config.refresh.policy, GraphRefreshPolicy::Leader);
    assert_eq!(config.refresh.backend, GraphRefreshBackend::Auto);
    assert_eq!(
        config.refresh.reconcile_interval_ms,
        DEFAULT_RECONCILE_INTERVAL_MS
    );
    assert!(config.materialization.include_fts);
    let materialization_json = serde_json::to_value(&config.materialization).unwrap();
    assert!(materialization_json.get("semantic_enrichment").is_none());
    assert!(materialization_json.get("semantic_provider_mode").is_none());
    assert!(materialization_json.get("worker_memory_mib").is_none());
    assert!(materialization_json.get("rust_memory_mib").is_none());
    assert_eq!(
        config.materialization.spill_chunk_mib,
        DEFAULT_SPILL_CHUNK_MIB
    );
    assert_eq!(
        config.materialization.max_parallelism,
        DEFAULT_MAX_PARALLELISM
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn direct_coordinated_reads_exclude_publication() {
    let root = unique_temp_dir("direct-parallel");
    fs::create_dir_all(&root).unwrap();
    let layout = DirectLayout::new(root.join("db.ldb"), root.join("manifest.json"));
    let store = crate::storage::direct::DirectStore::new(layout.clone()).unwrap();
    let first = store.coordinated_read().unwrap();
    let second = store.coordinated_read().unwrap();
    drop(first);
    assert!(
        try_open_locked(layout.writer_lock_path(), LockMode::Exclusive)
            .unwrap()
            .is_none()
    );
    drop(second);
    assert!(
        try_open_locked(layout.writer_lock_path(), LockMode::Exclusive)
            .unwrap()
            .is_some()
    );
    fs::remove_dir_all(root).unwrap();
}
