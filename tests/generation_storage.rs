#[path = "support/storage_maintenance/request.rs"]
mod request;
use codebase_graph::api::{
    CodebaseGraphApi, MaterializationRequest, OperationInvocation, OperationRequest, OutputFormat,
    RepoSelector, SyntaxSnapshot,
};
#[path = "support/syntax_generation.rs"]
mod syntax_generation;
use serde_json::{json, Value};
use std::fs;
#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use syntax_generation::generation;

static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[test]
fn managed_materialization_activates_generations_atomically() {
    let repo = temp_repo("managed_materialization_activates_generations_atomically");
    write_managed_config(&repo);
    write_source(&repo, "pub fn version() -> &'static str { \"v1\" }\n");

    let first = materialize_ok(&repo, None, None);
    assert_eq!(first["storage_format"], "syntax-v6");
    let storage_root = store(&repo);
    let first_generation = generation(&repo);
    let first_generation_root = generation_root(&storage_root, &first_generation);
    let lease = SyntaxSnapshot::open(&storage_root).unwrap();
    let old_tree = lease.tree("src/lib.rs").unwrap().tree;
    let old_bytes = fs::read(&first_generation_root).unwrap();
    let legacy = unverified_direct_pair(&repo);

    write_source(&repo, "pub fn version() -> &'static str { \"v2\" }\n");
    let second = materialize_ok(&repo, None, None);
    let second_generation = second["active_generation"]
        .as_str()
        .expect("managed publish should expose active generation")
        .to_string();
    assert_ne!(first_generation, second_generation);
    assert_eq!(generation(&repo), second_generation);
    assert_eq!(second["cleanup_pending"], true);
    assert_eq!(fs::read(&legacy).unwrap(), b"unverified legacy bytes");
    assert_eq!(fs::read(&first_generation_root).unwrap(), old_bytes);
    assert_eq!(lease.tree("src/lib.rs").unwrap().tree, old_tree);

    assert_ne!(
        lease.tree("src/lib.rs").unwrap().tree,
        SyntaxSnapshot::open(&storage_root)
            .unwrap()
            .tree("src/lib.rs")
            .unwrap()
            .tree
    );
    drop(lease);

    write_source(&repo, "pub fn version() -> &'static str { \"v3\" }\n");
    let third = materialize_ok(&repo, None, None);
    assert_eq!(third["storage_format"], "syntax-v6");
    assert!(third["cleanup_pending"].is_boolean());
    collect_managed_until_owned_idle(&repo);
    // No v6 reclamation is authorized solely by dropping the previous reader.
    assert_eq!(fs::read(&first_generation_root).unwrap(), old_bytes);
    assert_eq!(fs::read(&legacy).unwrap(), b"unverified legacy bytes");
    check_active(&repo, &third);
}

#[cfg(windows)]
#[test]
fn managed_reads_survive_deferred_retired_generation_deletion() {
    let repo = temp_repo("gc_busy");
    write_managed_config(&repo);
    write_source(&repo, "pub fn old_symbol() {}\n");
    materialize_ok(&repo, None, None);

    let storage_root = store(&repo);
    let old_generation = generation(&repo);
    let old_root = generation_root(&storage_root, &old_generation);
    let legacy = unverified_direct_pair(&repo);
    // Allow reads and writes, but deny deletion of this inventory.
    let held_file = OpenOptions::new()
        .read(true)
        .share_mode(0x0000_0001 | 0x0000_0002)
        .open(&old_root)
        .expect("old inventory should open without delete sharing");

    write_source(&repo, "pub fn new_symbol() {}\n");
    let published = materialize_ok(&repo, None, None);
    assert_eq!(published["cleanup_pending"], true);
    assert_eq!(fs::read(&legacy).unwrap(), b"unverified legacy bytes");
    let new_generation = generation(&repo);
    assert_ne!(new_generation, old_generation);
    assert_eq!(
        published["active_generation"].as_str(),
        Some(new_generation.as_str())
    );
    assert!(
        old_root.exists(),
        "busy retired generation must be preserved"
    );

    assert_eq!(
        read(&repo, "search", json!({"query":"new_symbol"}))["nodes"][0]["preview"],
        "new_symbol"
    );
    drop(held_file);
    write_source(&repo, "pub fn final_symbol() {}\n");
    let published = materialize_ok(&repo, None, None);
    assert!(published["cleanup_pending"].is_boolean());
    collect_managed_until_owned_idle(&repo);
    assert!(old_root.exists(), "unproven v6 generation must be retained");
}

#[cfg(unix)]
#[test]
fn managed_publish_failure_preserves_active_generation() {
    let repo = temp_repo("managed_publish_failure_preserves_active_generation");
    write_managed_config(&repo);
    write_source(&repo, "pub fn version() -> &'static str { \"stable\" }\n");

    materialize_ok(&repo, None, None);
    let storage_root = store(&repo);
    let original_generation = generation(&repo);

    let original_permissions = fs::metadata(&storage_root)
        .expect("storage root metadata should exist")
        .permissions()
        .mode();
    fs::set_permissions(&storage_root, fs::Permissions::from_mode(0o555))
        .expect("storage root should become read-only");

    write_source(&repo, "pub fn version() -> &'static str { \"broken\" }\n");
    let error = materialize_err(&repo, None, None);

    fs::set_permissions(
        &storage_root,
        fs::Permissions::from_mode(original_permissions),
    )
    .expect("storage root permissions should be restored");

    assert_eq!(error.code, "materialization_failed");
    assert_eq!(generation(&repo), original_generation);
    assert!(generation_root(&storage_root, &original_generation).exists());
}

#[test]
fn direct_materialization_rejects_custom_paths_and_cleans_shadow_files() {
    // Keep the longest staged connector path below Windows' classic MAX_PATH limit.
    let repo = temp_repo("direct_materialization");
    write_source(&repo, "pub fn direct_custom() -> bool { true }\n");

    let custom_root = repo.join("custom-output");
    fs::create_dir_all(&custom_root).expect("custom output root should exist");
    let db_path = custom_root.join("graph.ldb");
    let manifest_path = custom_root.join("manifest.json");

    let error = materialize_err(&repo, Some(db_path.clone()), Some(manifest_path.clone()));
    assert_eq!(error.code, "invalid_syntax_request");
    assert!(!store(&repo).exists());
    let payload = materialize_ok(&repo, None, None);
    check_active(&repo, &payload);
    assert_eq!(payload["pending_runs"], 0);
    assert_eq!(
        payload["cleanup_pending"],
        payload["maintenance"]["pending"]
    );
    assert!(!repo.join(".codebaseGraph/manifest.json").exists());
    assert_eq!(payload["artifacts_rebuilt"], 1);
    assert!(!store(&repo).join("publication").exists());
    assert_eq!(fs::read_dir(&custom_root).unwrap().count(), 0);
    let db_candidate = sibling_candidate_path(&db_path);
    let manifest_candidate = sibling_candidate_path(&manifest_path);
    assert!(!db_candidate.exists());
    assert!(!manifest_candidate.exists());
}

#[test]
fn direct_search_index_publishes_with_the_tree_and_remains_queryable() {
    let repo = temp_repo("direct_search_sidecars");
    write_source(&repo, "pub fn searchable_sidecar() -> bool { true }\n");
    let mut request = materialize_request(&repo, None, None);
    request.include_fts = true;
    let error = CodebaseGraphApi::new()
        .execute_operation(&OperationRequest::Materialize(request))
        .unwrap_err();
    assert_eq!(error.code, "unsupported_operation");
    assert!(!store(&repo).exists());
    let payload = materialize_ok(&repo, None, None);
    check_active(&repo, &payload);
    assert!(payload.get("search_backend").is_none());
    let snapshot = SyntaxSnapshot::open(&store(&repo)).unwrap();
    assert_eq!(snapshot.paths_for_kind("identifier"), ["src/lib.rs"]);
    let result = read(
        &repo,
        "search",
        json!({"kind":"identifier","label":"searchable_sidecar"}),
    );
    assert_eq!(result["nodes"][0]["preview"], "searchable_sidecar");
    assert_eq!(result["nodes"][0]["id"]["path"], "src/lib.rs");
    for entry in walkdir::WalkDir::new(repo.join(".codebaseGraph")) {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy();
        assert!(
            !name.contains(".ldb") && !name.ends_with(".candidate"),
            "{name}"
        );
    }
}

#[test]
fn managed_materialization_survives_ten_updates_without_generation_leaks() {
    // Keep nested staging paths below the classic Windows MAX_PATH limit.
    let repo = temp_repo("managed_generation_churn");
    write_managed_config(&repo);
    let storage_root = store(&repo);

    let mut published = std::collections::BTreeSet::new();
    for index in 0..10 {
        eprintln!("generation churn publishing revision {} of 10", index + 1);
        write_source(
            &repo,
            &format!("pub fn churned() -> usize {{ {} }}\n", index + 1),
        );
        let payload = materialize_ok(&repo, None, None);
        check_active(&repo, &payload);
        assert!(published.insert(generation(&repo)));
    }

    eprintln!("generation churn collecting after ten updates");
    collect_managed_until_owned_idle(&repo);
    let names = fs::read_dir(&storage_root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        names
            .iter()
            .filter(|s| s.starts_with("generation-"))
            .count(),
        10
    );
    assert_eq!(names.iter().filter(|s| s.starts_with("tree-")).count(), 10);
    assert_eq!(names.iter().filter(|s| s.starts_with("active")).count(), 1);
    assert!(!names
        .iter()
        .any(|s| s.starts_with(".active.tmp.") || s.starts_with("publication")));
    let query = read(
        &repo,
        "query",
        json!({"language":"rust","query":"(function_item name: (identifier) @name)","limit":1}),
    );
    assert_eq!(query["matches"].as_array().unwrap().len(), 1);
    assert_eq!(
        query["matches"][0]["captures"][0]["id"]["path"],
        "src/lib.rs"
    );

    let clean_repo = temp_repo("managed_materialization_clean_control");
    write_managed_config(&clean_repo);
    write_source(&clean_repo, "pub fn churned() -> usize { 10 }\n");
    materialize_ok(&clean_repo, None, None);
    assert_eq!(generation(&repo), generation(&clean_repo));
    let churned_size = physical_size(&storage_root);
    let clean_size = physical_size(&store(&clean_repo));
    let allowance = (clean_size / 10).max(8 * 1024 * 1024);
    assert!(
        churned_size <= clean_size.saturating_add(allowance),
        "churned syntax store used {churned_size} bytes; clean control used {clean_size} bytes"
    );
}

// Health is read-only. Drive bounded cleanup via authorized no-op publications.
fn collect_managed_until_owned_idle(repo: &Path) {
    let storage = repo.join(".codebaseGraph/storage");
    let active = generation(repo);
    let receipts = receipt_count::count(&storage, &["runs", "workers", "phases"]);
    let attempts = 128 + 16 * (receipts + fs::read_dir(store(repo)).unwrap().count());
    let mut last = Value::Null;
    for _ in 0..attempts {
        last = materialize_ok(repo, None, None);
        assert_eq!(last["skipped"], true);
        assert_eq!(last["artifacts_rebuilt"], 0);
        assert_eq!(last["artifacts_reused"], 1);
        let health = std::process::Command::new(env!("CARGO_BIN_EXE_codebase-graph"))
            .args(["check-health", "--repo-root"])
            .arg(repo)
            .arg("--json")
            .output()
            .unwrap();
        assert!(
            health.status.success(),
            "{}",
            String::from_utf8_lossy(&health.stderr)
        );
        let status: Value = serde_json::from_slice(&health.stdout).unwrap();
        assert_eq!(status["graph_readable"], true);
        assert_eq!(status["generation"], active);
        assert_eq!(generation(repo), active);
        let maintenance = &last["maintenance"];
        assert!(
            maintenance["errors"].as_array().unwrap().is_empty(),
            "{last}"
        );
        for field in ["attempted_entries", "deleted_entries"] {
            if let Some(entries) = maintenance["last_attempt"][field].as_u64() {
                assert!(entries <= 100, "shipping mutation grant exceeded: {last}");
            }
        }
        let empty = |name: &str| match fs::read_dir(storage.join(name)) {
            Ok(mut entries) => entries.next().is_none(),
            Err(error) => {
                assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
                true
            }
        };
        let artifacts = storage.join("artifacts");
        let keys = fs::read_dir(&artifacts)
            .unwrap()
            .filter(|e| {
                e.as_ref().unwrap().file_type().unwrap().is_dir()
                    && !e
                        .as_ref()
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with('.')
            })
            .count();
        if empty("generations")
            && empty("runs")
            && empty("workers")
            && keys == 0
            && fs::metadata(artifacts.join(".publication.stream"))
                .unwrap()
                .len()
                == 0
        {
            assert_eq!(last["pending_runs"], 0);
            return;
        }
    }
    panic!("shipping bounded collection did not reach owned idle: {last}");
}

fn materialize_ok(
    repo_root: &Path,
    db_path: Option<PathBuf>,
    manifest_path: Option<PathBuf>,
) -> serde_json::Value {
    CodebaseGraphApi::new()
        .execute_operation(&OperationRequest::Materialize(materialize_request(
            repo_root,
            db_path,
            manifest_path,
        )))
        .expect("materialization should succeed")
        .payload
}

fn materialize_err(
    repo_root: &Path,
    db_path: Option<PathBuf>,
    manifest_path: Option<PathBuf>,
) -> codebase_graph::api::ApiError {
    CodebaseGraphApi::new()
        .execute_operation(&OperationRequest::Materialize(materialize_request(
            repo_root,
            db_path,
            manifest_path,
        )))
        .expect_err("materialization should fail")
}

fn materialize_request(
    repo_root: &Path,
    db_path: Option<PathBuf>,
    manifest_path: Option<PathBuf>,
) -> MaterializationRequest {
    request::materialization(
        RepoSelector {
            repo_root: Some(repo_root.to_path_buf()),
            config_path: None,
            db_path,
            manifest_path,
        },
        "full",
        false,
        None,
    )
}

// Existing v5 bytes are a cleanup obligation. A valid path and manifest
// alone must not confer permission to collect them, even after reader exit.
fn unverified_direct_pair(repo: &Path) -> PathBuf {
    let state = repo.join(".codebaseGraph");
    let db = state.join(format!(
        "{}_graph.ldb",
        repo.file_name().unwrap().to_str().unwrap()
    ));
    fs::write(&db, b"unverified legacy bytes").unwrap();
    fs::write(state.join("manifest.json"),r#"{"schema_version":5,"ontology":"code_ontology_v1","parser_version":"native-rust-cli-v1","files":{}}"#).unwrap();
    db
}

fn write_managed_config(repo_root: &Path) {
    let state_root = repo_root.join(".codebaseGraph");
    fs::create_dir_all(&state_root).expect("state root should exist");
    fs::write(
        state_root.join("config.json"),
        serde_json::to_vec_pretty(&json!({
            "schema_version": 2,
            "repo_root": repo_root,
        }))
        .expect("config should serialize"),
    )
    .expect("config should be written");
}

fn write_source(repo_root: &Path, source: &str) {
    let src_dir = repo_root.join("src");
    fs::create_dir_all(&src_dir).expect("src dir should exist");
    fs::write(src_dir.join("lib.rs"), source).expect("source should be written");
}

fn store(repo: &Path) -> PathBuf {
    repo.join(".codebaseGraph/syntax-v6")
}
fn generation_root(store: &Path, generation: &str) -> PathBuf {
    let prefix = format!("generation-{generation}-");
    let matches = fs::read_dir(store)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(&prefix)
        })
        .collect::<Vec<_>>();
    assert_eq!(matches.len(), 1);
    matches[0].clone()
}
fn check_active(repo: &Path, payload: &Value) {
    assert_eq!(payload["storage_format"], "syntax-v6");
    assert_eq!(payload["active_generation"], generation(repo));
    let path = generation_root(&store(repo), &generation(repo));
    let data: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(data["version"], 1);
    assert_eq!(data["files"].as_array().unwrap().len(), 1);
    assert_eq!(data["files"][0]["path"], "src/lib.rs");
    let key = data["files"][0]["key"].as_str().unwrap();
    assert_eq!(key.len(), 64);
    assert!(data["frames"][key].is_object());
    assert!(SyntaxSnapshot::open(&store(repo))
        .unwrap()
        .tree("src/lib.rs")
        .is_ok());
}
fn read(repo: &Path, id: &str, arguments: Value) -> Value {
    CodebaseGraphApi::new()
        .execute_invocation(
            id,
            &OperationInvocation {
                repo: RepoSelector {
                    repo_root: Some(repo.into()),
                    ..Default::default()
                },
                output_format: OutputFormat::Typed,
                arguments,
            },
        )
        .unwrap()
        .payload
}

fn sibling_candidate_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("graph");
    path.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!(".{file_name}.candidate"))
}

fn physical_size(root: &Path) -> u64 {
    fs::read_dir(root)
        .unwrap()
        .map(|entry| allocated_size(&entry.unwrap().metadata().unwrap()))
        .sum()
}

#[cfg(unix)]
fn allocated_size(metadata: &fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    metadata.blocks().saturating_mul(512)
}

#[cfg(not(unix))]
fn allocated_size(metadata: &fs::Metadata) -> u64 {
    metadata.len()
}

fn temp_repo(name: &str) -> PathBuf {
    let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "codebase_graph_generation_storage_{name}_{}_{}",
        std::process::id(),
        sequence
    ));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap_or_else(|error| {
            panic!(
                "failed to remove stale temp dir {}: {error}",
                root.display()
            )
        });
    }
    fs::create_dir_all(&root)
        .unwrap_or_else(|error| panic!("failed to create temp dir {}: {error}", root.display()));
    fs::canonicalize(&root)
        .unwrap_or_else(|error| panic!("failed to resolve temp dir {}: {error}", root.display()))
}
#[path = "support/storage_maintenance/receipt_count.rs"]
mod receipt_count;
