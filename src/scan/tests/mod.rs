use super::spool::{copy_snapshot, spool_stable_source, SOURCE_SNAPSHOT_DIRECTORY};
use super::*;
use crate::hash;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[test]
fn snapshot_hashing_keeps_the_exclusive_creator_open_until_publication() {
    let root = std::env::temp_dir().join(format!(
        "snapshot-private-{}",
        crate::storage::layout::generation::managed_generation_id()
    ));
    fs::create_dir(&root).unwrap();
    let source = root.join("source.rs");
    let temporary = root.join("temporary");
    let destination = root.join("published");
    fs::write(&source, b"fn preserved() {}\n").unwrap();
    let (length, output, digest) = copy_snapshot(&source, &temporary, &destination).unwrap();
    assert_eq!(length, fs::metadata(&source).unwrap().len());
    assert_eq!(digest, hash::sha256_file(&source).unwrap());
    #[cfg(windows)]
    assert_eq!(
        fs::File::open(&temporary).unwrap_err().raw_os_error(),
        Some(32)
    );
    output.unwrap().publish_recorded(&destination).unwrap();
    assert!(!temporary.exists());
    assert_eq!(fs::read(&destination).unwrap(), fs::read(&source).unwrap());
    fs::remove_dir_all(root).unwrap();
}
use crate::protocol::{
    LanguageProfile, ManifestEntry, NativeManifest, OntologySchema,
    MATERIALIZATION_MANIFEST_SCHEMA_VERSION,
};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(prefix: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn request(
    root: &Path,
    previous_manifest: Option<NativeManifest>,
) -> NativeSyntaxMaterializationRequest {
    NativeSyntaxMaterializationRequest {
        source_root: root.to_string_lossy().into_owned(),
        repository_label: "scan-test".to_string(),
        mode: "changed".to_string(),
        parser_version: "native-test".to_string(),
        manifest_schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        ontology_schema: OntologySchema::default(),
        previous_manifest,
        profiles: Vec::new(),
        excluded_parts: Vec::new(),
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        ignore_patterns: Vec::new(),
        candidate_paths: vec!["src/caller.rs".to_string()],
        artifact_root: root
            .join(".codebaseGraph/artifacts")
            .to_string_lossy()
            .into_owned(),
        db_path: root
            .join(".codebaseGraph/graph.ldb")
            .to_string_lossy()
            .into_owned(),
        include_fts: false,
        schema_statements: Vec::new(),
        staging_dir: root
            .join(".codebaseGraph/staging")
            .to_string_lossy()
            .into_owned(),
        atomic_rebuild: false,
        strict: true,
        parallel: false,
        spill_chunk_mib: 32,
        max_parallelism: 2,
        progress: false,
    }
}

fn manifest_entry(path: &str, artifact_key: Option<&str>) -> ManifestEntry {
    ManifestEntry {
        path: path.to_string(),
        content_hash: "hash".to_string(),
        language: "rust".to_string(),
        partition_id: crate::hash::partition_id(path),
        artifact_key: artifact_key.map(str::to_string),
        node_ids: Vec::new(),
        edge_ids: Vec::new(),
        node_types: BTreeMap::new(),
        edge_types: BTreeMap::new(),
        node_count: 0,
        edge_count: 0,
        materialized_at: "unix:0".to_string(),
    }
}

#[test]
fn v1_manifest_forces_full_scan_even_with_candidate_paths() {
    let root = unique_temp_dir("codebase-graph-scan-upgrade");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/caller.rs"), "fn caller() { helper(); }\n").unwrap();
    fs::write(root.join("src/helper.rs"), "fn helper() {}\n").unwrap();

    let previous = NativeManifest {
        schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        parser_version: "native-test".to_string(),
        graph_build_digest: None,
        search_backend: None,
        files: BTreeMap::from([
            (
                "src/caller.rs".to_string(),
                manifest_entry("src/caller.rs", None),
            ),
            (
                "src/helper.rs".to_string(),
                manifest_entry("src/helper.rs", None),
            ),
        ]),
    };

    let scan = scan_sources(&request(&root, Some(previous))).unwrap();

    assert!(scan.diff.force_rebuild);
    assert_eq!(scan.supported.len(), 2);
    assert!(scan.diff.added.contains(&"src/helper.rs".to_string()));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn prior_manifest_schema_forces_a_full_rebuild() {
    let root = unique_temp_dir("codebase-graph-scan-schema-upgrade");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/caller.rs"), "fn caller() {}\n").unwrap();
    let mut request = request(&root, None);
    request.manifest_schema_version = MATERIALIZATION_MANIFEST_SCHEMA_VERSION;
    let digest = request.graph_build_compatibility_digest().unwrap();
    request.previous_manifest = Some(NativeManifest {
        schema_version: MATERIALIZATION_MANIFEST_SCHEMA_VERSION - 1,
        ontology: "code_ontology_v1".to_string(),
        parser_version: "native-test".to_string(),
        graph_build_digest: Some(digest),
        search_backend: None,
        files: BTreeMap::from([(
            "src/caller.rs".to_string(),
            manifest_entry(
                "src/caller.rs",
                Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            ),
        )]),
    });

    let scan = scan_sources(&request).unwrap();

    assert!(scan.diff.force_rebuild);
    assert_eq!(scan.diff.added, vec!["src/caller.rs"]);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn custom_profiles_require_a_non_empty_grammar_version() {
    let root = unique_temp_dir("codebase-graph-scan-profile-version");
    let mut request = request(&root, None);
    request.profiles = vec![LanguageProfile {
        language: "custom".to_string(),
        suffixes: vec![".custom".to_string()],
        grammar_package: "custom_grammar".to_string(),
        grammar_version: String::new(),
        root_node_types: Vec::new(),
        capture_mappings: Vec::new(),
    }];

    let error = match scan_sources(&request) {
        Ok(_) => panic!("empty grammar versions must be rejected"),
        Err(error) => error,
    };

    assert!(error
        .to_string()
        .contains("language profile custom requires grammar_version"));
}

#[test]
fn scan_spools_only_paths_that_require_rebuilding() {
    let root = unique_temp_dir("codebase-graph-scan-required-snapshots");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/changed.rs"), "fn changed() {}\n").unwrap();
    fs::write(root.join("src/reused.rs"), "fn reused() {}\n").unwrap();

    let initial_request = request(&root, None);
    let initial = scan_sources(&initial_request).unwrap();
    let digest = initial_request.graph_build_compatibility_digest().unwrap();
    let previous = NativeManifest {
        schema_version: initial_request.manifest_schema_version,
        ontology: initial_request.ontology.clone(),
        parser_version: initial_request.parser_version.clone(),
        graph_build_digest: Some(digest),
        search_backend: None,
        files: initial
            .supported
            .iter()
            .map(|(path, snapshot)| {
                let mut entry = manifest_entry(path, Some(&"a".repeat(64)));
                entry.content_hash = snapshot.content_hash.clone();
                entry.language = snapshot.language.clone().unwrap();
                (path.clone(), entry)
            })
            .collect(),
    };
    fs::write(root.join("src/changed.rs"), "fn changed() { reused(); }\n").unwrap();

    let scan = scan_sources(&request(&root, Some(previous))).unwrap();
    let changed = &scan.supported["src/changed.rs"];
    let reused = &scan.supported["src/reused.rs"];

    assert!(Path::new(&changed.absolute_path)
        .components()
        .any(|component| component.as_os_str() == SOURCE_SNAPSHOT_DIRECTORY));
    assert_eq!(
        PathBuf::from(&reused.absolute_path),
        root.join("src/reused.rs")
    );
    assert!(scan
        .supported
        .values()
        .all(|snapshot| snapshot.source.is_none()));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn snapshot_copy_rejects_content_that_no_longer_matches_scan_metadata() {
    let root = unique_temp_dir("codebase-graph-scan-unstable-snapshot");
    fs::create_dir_all(&root).unwrap();
    let source = root.join("source.rs");
    let snapshots = root.join("snapshots");
    fs::write(&source, "fn current() {}\n").unwrap();

    let error = spool_stable_source(&source, &snapshots, "source.rs", "stale-hash").unwrap_err();

    assert!(matches!(error, NativeError::SourceChanged { path } if path == "source.rs"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn snapshot_copy_reports_a_source_that_disappeared_after_discovery() {
    let root = unique_temp_dir("codebase-graph-scan-disappeared-source");
    fs::create_dir_all(&root).unwrap();
    let source = root.join("missing.rs");
    let snapshots = root.join("snapshots");

    let error = spool_stable_source(&source, &snapshots, "missing.rs", "stale-hash").unwrap_err();

    assert!(matches!(error, NativeError::SourceChanged { path } if path == "missing.rs"));
    let _ = fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn scan_prunes_unreadable_hard_excluded_subtrees_before_traversal() {
    let root = unique_temp_dir("codebase-graph-scan-unreadable-excluded");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("node_modules/hidden")).unwrap();
    fs::write(root.join("src/allowed.rs"), "fn allowed() {}\n").unwrap();
    fs::write(
        root.join("node_modules/hidden/ignored.rs"),
        "fn ignored() {}\n",
    )
    .unwrap();
    let excluded = root.join("node_modules");
    fs::set_permissions(&excluded, fs::Permissions::from_mode(0o000)).unwrap();

    let mut request = request(&root, None);
    request.excluded_parts = vec!["node_modules".to_string()];
    let result = scan_sources(&request);

    // Restore access before asserting so a failure never leaves the temp
    // tree with an inaccessible directory.
    fs::set_permissions(&excluded, fs::Permissions::from_mode(0o755)).unwrap();
    let scan = result.unwrap();
    assert!(scan.supported.contains_key("src/allowed.rs"));
    assert!(!scan
        .supported
        .keys()
        .any(|path| path.starts_with("node_modules/")));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn scan_excludes_generated_output_unless_explicitly_included() {
    let root = unique_temp_dir("codebase-graph-scan-generated-output");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join(".kwiki/site")).unwrap();
    fs::write(root.join("src/allowed.rs"), "fn allowed() {}\n").unwrap();
    fs::write(root.join(".kwiki/site/generated.rs"), "fn generated() {}\n").unwrap();

    let default_scan = scan_sources(&request(&root, None)).unwrap();
    assert!(default_scan.supported.contains_key("src/allowed.rs"));
    assert!(!default_scan
        .supported
        .contains_key(".kwiki/site/generated.rs"));

    let mut explicit_request = request(&root, None);
    explicit_request.include_patterns = vec![".kwiki/site/*.rs".to_string()];
    let explicit_scan = scan_sources(&explicit_request).unwrap();
    assert!(explicit_scan
        .supported
        .contains_key(".kwiki/site/generated.rs"));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn v2_manifest_scans_all_supported_files_even_with_candidate_paths() {
    let root = unique_temp_dir("codebase-graph-scan-v2");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/caller.rs"), "fn caller() { helper(); }\n").unwrap();
    fs::write(root.join("src/helper.rs"), "fn helper() {}\n").unwrap();
    let compatible_digest = request(&root, None)
        .graph_build_compatibility_digest()
        .unwrap();

    let previous = NativeManifest {
        schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        parser_version: "native-test".to_string(),
        graph_build_digest: Some(compatible_digest),
        search_backend: None,
        files: BTreeMap::from([
            (
                "src/caller.rs".to_string(),
                manifest_entry(
                    "src/caller.rs",
                    Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                ),
            ),
            (
                "src/helper.rs".to_string(),
                manifest_entry(
                    "src/helper.rs",
                    Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
                ),
            ),
        ]),
    };

    let scan = scan_sources(&request(&root, Some(previous))).unwrap();

    assert!(!scan.diff.force_rebuild);
    assert_eq!(scan.supported.len(), 2);
    assert!(scan.supported.contains_key("src/caller.rs"));
    assert!(scan.supported.contains_key("src/helper.rs"));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn digest_mismatch_forces_full_scan_but_atomic_rebuild_does_not() {
    let root = unique_temp_dir("codebase-graph-scan-digest");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/caller.rs"), "fn caller() { helper(); }\n").unwrap();
    fs::write(root.join("src/helper.rs"), "fn helper() {}\n").unwrap();

    let initial_request = request(&root, None);
    let digest = initial_request.graph_build_compatibility_digest().unwrap();
    let previous = NativeManifest {
        schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        parser_version: "native-test".to_string(),
        graph_build_digest: Some("stale".to_string()),
        search_backend: None,
        files: BTreeMap::from([
            (
                "src/caller.rs".to_string(),
                manifest_entry(
                    "src/caller.rs",
                    Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                ),
            ),
            (
                "src/helper.rs".to_string(),
                manifest_entry(
                    "src/helper.rs",
                    Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
                ),
            ),
        ]),
    };
    let mismatched_request = request(&root, Some(previous));
    let mismatched = scan_sources(&mismatched_request).unwrap();
    assert!(mismatched.diff.force_rebuild);
    assert_eq!(mismatched.supported.len(), 2);

    let mut atomic_request = request(&root, None);
    atomic_request.atomic_rebuild = true;
    let previous = NativeManifest {
        schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        parser_version: "native-test".to_string(),
        graph_build_digest: Some(digest),
        search_backend: None,
        files: BTreeMap::from([
            (
                "src/caller.rs".to_string(),
                manifest_entry(
                    "src/caller.rs",
                    Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                ),
            ),
            (
                "src/helper.rs".to_string(),
                manifest_entry(
                    "src/helper.rs",
                    Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
                ),
            ),
        ]),
    };
    atomic_request.previous_manifest = Some(previous);
    let atomic_rebuild = scan_sources(&atomic_request).unwrap();
    assert!(!atomic_rebuild.diff.force_rebuild);
    assert_eq!(atomic_rebuild.supported.len(), 2);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn candidate_paths_do_not_hide_other_changed_or_deleted_files() {
    let root = unique_temp_dir("codebase-graph-scan-global-diff");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/caller.rs"), "fn caller() { helper(); }\n").unwrap();
    fs::write(root.join("src/helper.rs"), "fn helper() {}\n").unwrap();
    fs::write(root.join("src/deleted.rs"), "fn deleted() {}\n").unwrap();

    let previous = NativeManifest {
        schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        parser_version: "native-test".to_string(),
        graph_build_digest: Some(
            request(&root, None)
                .graph_build_compatibility_digest()
                .unwrap(),
        ),
        search_backend: None,
        files: BTreeMap::from([
            (
                "src/caller.rs".to_string(),
                manifest_entry(
                    "src/caller.rs",
                    Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                ),
            ),
            (
                "src/helper.rs".to_string(),
                manifest_entry(
                    "src/helper.rs",
                    Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
                ),
            ),
            (
                "src/deleted.rs".to_string(),
                manifest_entry(
                    "src/deleted.rs",
                    Some("cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"),
                ),
            ),
        ]),
    };

    fs::write(root.join("src/helper.rs"), "fn helper() { caller(); }\n").unwrap();
    fs::remove_file(root.join("src/deleted.rs")).unwrap();

    let scan = scan_sources(&request(&root, Some(previous))).unwrap();

    assert!(scan.diff.modified.contains(&"src/helper.rs".to_string()));
    assert!(scan.diff.deleted.contains(&"src/deleted.rs".to_string()));
    assert!(scan.supported.contains_key("src/helper.rs"));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn missing_manifest_forces_rebuild_even_if_digest_check_is_skipped() {
    let input = request(Path::new("."), None);
    let diff = diff::compute_diff(&input, &BTreeMap::new(), false);
    assert!(diff.force_rebuild);
    assert!(diff.deleted.is_empty());
}

#[test]
fn unsupported_snapshot_skips_io_and_preserves_relative_name() {
    let snapshot =
        discovery::snapshot(Path::new("absent.unknown"), "absent.unknown".into(), None).unwrap();
    assert_eq!(snapshot.path, "absent.unknown");
    assert_eq!(snapshot.byte_len, 0);
    assert!(snapshot.content_hash.is_empty());
}

#[test]
fn stable_source_reuses_identical_snapshot_and_rejects_collision() {
    let root = unique_temp_dir("snapshot-collision");
    fs::create_dir_all(&root).unwrap();
    let source = root.join("source.rs");
    fs::write(&source, "original").unwrap();
    let digest = hash::sha256_file(&source).unwrap();
    let spool = || spool_stable_source(&source, &root, "source.rs", &digest);
    let published = spool().unwrap();
    assert_eq!(spool().unwrap(), published);
    fs::write(&published.0, "collision").unwrap();
    assert!(
        matches!(spool(), Err(NativeError::InvalidInput(message)) if message.contains("collision"))
    );
    assert_eq!(fs::read(&published.0).unwrap(), b"collision");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn idle_probe_cancels_without_staging_source_bytes() {
    let root = unique_temp_dir("refresh-diff");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("changed.rs"), "fn changed() {}").unwrap();
    let input = request(&root, None);
    let error = refresh_diff(&input, &|| true).unwrap_err();
    assert!(error.to_string().contains("materialization_cancelled"));
    let diff = refresh_diff(&input, &|| false).unwrap();
    assert_eq!(diff.added, ["changed.rs"]);
    assert!(!Path::new(&input.staging_dir).exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn idle_probe_cancels_during_a_single_large_source() {
    let root = unique_temp_dir("refresh-in-flight");
    fs::create_dir_all(&root).unwrap();
    fs::File::create(root.join("large.rs"))
        .unwrap()
        .set_len(5 * 1024 * 1024)
        .unwrap();
    let input = request(&root, None);
    let checks = std::cell::Cell::new(0);
    let result = refresh_diff(&input, &|| {
        checks.set(checks.get() + 1);
        checks.get() >= 4
    });
    fs::remove_dir_all(root).unwrap();
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("materialization_cancelled"));
}
