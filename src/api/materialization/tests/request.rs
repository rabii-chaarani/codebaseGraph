use super::super::request::request_manifest_path;
use super::super::{build_request, execute_materialization_request, MaterializeOptions};
use super::unique_temp_dir;
use crate::api::contracts::OutputFormat;
use serde_json::json;
use std::fs;

#[test]
fn native_request_source_root_must_match_a_bound_repository_identity() {
    let selected_root = unique_temp_dir("codebase-graph-materialization-identity-source");
    let request_root = unique_temp_dir("codebase-graph-materialization-identity-request");
    fs::create_dir_all(&selected_root).unwrap();
    fs::create_dir_all(&request_root).unwrap();
    let options = MaterializeOptions {
        source_root: Some(selected_root.clone()),
        mode: "full".to_string(),
        ..MaterializeOptions::default()
    };
    let mut request = build_request(&options).unwrap();
    request.source_root = request_root.to_string_lossy().into_owned();
    let error = execute_materialization_request(&options, request).unwrap_err();
    assert!(error.contains("source root"));
    assert!(error.contains("does not match"));
    assert!(!selected_root.join(".codebaseGraph").exists());

    let _ = fs::remove_dir_all(selected_root);
    let _ = fs::remove_dir_all(request_root);
}

#[test]
fn public_materialization_request_preserves_transport_fields_without_preparation() {
    let root = unique_temp_dir("codebase-graph-api-materialization-request");
    fs::create_dir_all(&root).expect("temp root should exist");
    let request_path = root.join("request.json");

    let request = MaterializeOptions {
        native_request: Some(request_path.clone()),
        source_root: Some(root.clone()),
        db: Some(root.join("graph.ldb")),
        manifest: Some(root.join("manifest.json")),
        mode: "changed".to_string(),
        include_fts: true,
        use_git: true,
        git_diff: true,
        git_base: Some("origin/main".to_string()),
        include_patterns: vec!["src/**/*.rs".to_string()],
        exclude_patterns: vec!["target/**".to_string()],
        candidate_paths: vec!["src/lib.rs".to_string()],
        parallel: false,
        progress: true,
        ..MaterializeOptions::default()
    }
    .to_request(OutputFormat::Typed);

    assert_eq!(request.native_request_path, Some(request_path));
    assert_eq!(request.repo.repo_root, Some(root.clone()));
    assert_eq!(request.repo.db_path, Some(root.join("graph.ldb")));
    assert_eq!(request.include_patterns, vec!["src/**/*.rs"]);
    assert_eq!(request.exclude_patterns, vec!["target/**"]);
    assert_eq!(request.candidate_paths, vec!["src/lib.rs"]);
    assert_eq!(request.git_base.as_deref(), Some("origin/main"));
    assert_eq!(request.output_format, OutputFormat::Typed);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn build_request_ignores_legacy_manifest_and_merges_config_rules() {
    let root = unique_temp_dir("codebase-graph-api-build-request");
    let state_dir = root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).expect("state directory should exist");
    fs::write(
        state_dir.join("config.json"),
        serde_json::to_vec(&json!({
            "materialization": {
                "include": ["src/**/*.rs"],
                "exclude": ["target/**"],
                "spill_chunk_mib": 16,
                "max_parallelism": 1
            }
        }))
        .expect("config should serialize"),
    )
    .expect("config should be written");
    fs::write(
        state_dir.join("manifest.json"),
        serde_json::to_vec(&json!({
            "schema_version": 1,
            "ontology": "code_ontology_v1",
            "parser_version": "native-test",
            "files": {}
        }))
        .expect("manifest should serialize"),
    )
    .expect("manifest should be written");
    fs::write(root.join(".codebaseGraphignore"), "build/\n# note\n").expect("ignore file");

    let request = build_request(&MaterializeOptions {
        source_root: Some(root.clone()),
        plan_only: true,
        mode: "full".to_string(),
        include_fts: true,
        use_git: false,
        include_patterns: vec!["tests/**/*.rs".to_string()],
        exclude_patterns: vec!["dist/**".to_string()],
        parallel: true,
        ..MaterializeOptions::default()
    })
    .expect("request should build");

    assert_eq!(
        request.repository_label,
        root.file_name()
            .and_then(|value| value.to_str())
            .expect("temp root should have a file name")
    );
    let payload = serde_json::to_value(&request).unwrap();
    for retired in [
        "previous_manifest",
        "ontology",
        "ontology_schema",
        "staging_dir",
        "schema_statements",
        "artifact_root",
    ] {
        assert!(payload.get(retired).is_none());
    }
    assert_eq!(
        request.include_patterns,
        vec!["src/**/*.rs".to_string(), "tests/**/*.rs".to_string()]
    );
    assert_eq!(
        request.exclude_patterns,
        vec!["target/**".to_string(), "dist/**".to_string()]
    );
    assert_eq!(request.ignore_patterns, vec!["build/".to_string()]);
    assert!(request.candidate_paths.is_empty());
    assert_eq!(request.spill_chunk_mib, 16);
    assert_eq!(request.max_parallelism, 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn materialization_option_limits_override_install_config() {
    let root = unique_temp_dir("codebase-graph-api-build-limit-override");
    let state_dir = root.join(".codebaseGraph");
    fs::create_dir_all(&state_dir).unwrap();
    fs::write(
        state_dir.join("config.json"),
        serde_json::to_vec(&json!({
            "materialization": {
                "spill_chunk_mib": 16,
                "max_parallelism": 1
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let request = build_request(&MaterializeOptions {
        source_root: Some(root.clone()),
        spill_chunk_mib: Some(32),
        max_parallelism: Some(2),
        ..MaterializeOptions::default()
    })
    .unwrap();

    assert_eq!(request.spill_chunk_mib, 32);
    assert_eq!(request.max_parallelism, 2);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn request_manifest_path_uses_override_for_native_requests_only_when_present() {
    let root = unique_temp_dir("codebase-graph-api-manifest-path");
    fs::create_dir_all(&root).expect("temp root should exist");
    let override_path = root.join("override-manifest.json");

    let native = request_manifest_path(&MaterializeOptions {
        native_request: Some(root.join("request.json")),
        manifest: Some(override_path.clone()),
        ..MaterializeOptions::default()
    });
    assert_eq!(native, Some(override_path.clone()));

    let direct = request_manifest_path(&MaterializeOptions {
        source_root: Some(root.clone()),
        ..MaterializeOptions::default()
    });
    assert_eq!(
        direct,
        Some(
            root.canonicalize()
                .expect("temp root should canonicalize")
                .join(".codebaseGraph")
                .join("manifest.json")
        )
    );
    let _ = fs::remove_dir_all(root);
}
