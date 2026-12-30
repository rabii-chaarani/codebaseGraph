use super::{
    LanguageProfile, ManifestEntry, NativeManifest, NativeSyntaxMaterializationRequest,
    SearchBackendMetadata, SEARCH_BACKEND_FORMAT_VERSION,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn request_json(parallel_field: &str) -> String {
    format!(
        r#"{{
  "source_root": "/repo",
  "repository_label": "repo",
  "mode": "changed",
  "parser_version": "native-test",
  "manifest_schema_version": 1,
  "ontology": "code_ontology_v1",
  "profiles": [],
  "excluded_parts": [],
  "artifact_root": "",
  "db_path": "/repo/.codebaseGraph/graph.lbug",
  "include_fts": true,
  "staging_dir": "/repo/.codebaseGraph/native-staging"{parallel_field}
}}"#
    )
}

#[test]
fn native_materialization_request_defaults_parallel_to_true() {
    let request: NativeSyntaxMaterializationRequest =
        serde_json::from_str(&request_json("")).unwrap();

    assert!(request.parallel);
    assert_eq!(request.spill_chunk_mib, 32);
    assert_eq!(request.max_parallelism, 2);
    assert_eq!(
        crate::api::syntax::store(std::path::Path::new(&request.source_root)).unwrap(),
        PathBuf::from("/repo/.codebaseGraph/syntax-v6")
    );
}

#[test]
fn native_materialization_request_preserves_explicit_parallel_false() {
    let request: NativeSyntaxMaterializationRequest =
        serde_json::from_str(&request_json(r#", "parallel": false"#)).unwrap();

    assert!(!request.parallel);
}

#[test]
fn native_materialization_request_validates_positive_execution_options() {
    let mut request: NativeSyntaxMaterializationRequest =
        serde_json::from_str(&request_json("")).unwrap();
    request.spill_chunk_mib = 0;
    assert!(request.validate_execution_options().is_err());
}

#[test]
fn language_profile_requires_grammar_version_when_deserialized() {
    let profile = serde_json::from_str::<LanguageProfile>(
        r#"{
                "language": "custom",
                "grammar_package": "custom_grammar",
                "root_node_types": [],
                "capture_mappings": []
            }"#,
    );

    assert!(profile.is_err());
}

#[test]
fn legacy_manifest_deserializes_without_optional_artifact_fields() {
    let manifest: NativeManifest = serde_json::from_str(
        r#"{
                "schema_version": 1,
                "ontology": "code_ontology_v1",
                "parser_version": "native-test",
                "files": {
                    "src/lib.rs": {
                        "path": "src/lib.rs",
                        "content_hash": "hash",
                        "language": "rust",
                        "partition_id": "partition",
                        "node_ids": [],
                        "edge_ids": [],
                        "node_types": {},
                        "edge_types": {},
                        "materialized_at": "unix:0"
                    }
                }
            }"#,
    )
    .unwrap();

    assert_eq!(manifest.graph_build_digest, None);
    assert_eq!(manifest.search_backend, None);
    assert_eq!(manifest.files["src/lib.rs"].artifact_key, None,);
}

#[test]
fn optional_manifest_artifact_fields_roundtrip() {
    let mut manifest = NativeManifest {
        schema_version: 2,
        ontology: "code_ontology_v1".to_string(),
        parser_version: "native-test".to_string(),
        graph_build_digest: Some("digest".to_string()),
        search_backend: None,
        files: BTreeMap::from([("src/lib.rs".to_string(), artifact_entry())]),
    };

    let encoded = serde_json::to_string(&manifest).unwrap();
    let decoded: NativeManifest = serde_json::from_str(&encoded).unwrap();

    assert_eq!(decoded.graph_build_digest.as_deref(), Some("digest"));
    assert_eq!(decoded.search_backend, None);
    assert_eq!(
        decoded.files["src/lib.rs"].artifact_key.as_deref(),
        Some("artifact")
    );

    manifest.graph_build_digest = None;
    manifest.files.get_mut("src/lib.rs").unwrap().artifact_key = None;
    let encoded = serde_json::to_string(&manifest).unwrap();
    assert!(!encoded.contains("graph_build_digest"));
    assert!(!encoded.contains("artifact_key"));
    assert!(!encoded.contains("node_ids"));
    assert!(!encoded.contains("edge_ids"));
    assert!(!encoded.contains("node_types"));
    assert!(!encoded.contains("edge_types"));
}

#[test]
fn manifest_search_backend_metadata_roundtrips_with_checksums() {
    let metadata = SearchBackendMetadata {
        backend: "sidecar".to_string(),
        format_version: SEARCH_BACKEND_FORMAT_VERSION,
        files: BTreeMap::from([("search.lexicon.bin".to_string(), "a".repeat(64))]),
        document_count: 3,
        term_count: 5,
        total_tokens: 8,
    };
    let encoded = serde_json::to_string(&metadata).unwrap();
    let decoded: SearchBackendMetadata = serde_json::from_str(&encoded).unwrap();

    assert_eq!(decoded, metadata);
}

#[test]
fn compact_v5_manifest_entry_omits_artifact_local_row_identity() {
    let entry = compact_entry("File", "Contains");

    let value = serde_json::to_value(entry).unwrap();
    let object = value.as_object().unwrap();
    assert_eq!(object.len(), 8);
    for key in [
        "path",
        "content_hash",
        "language",
        "partition_id",
        "artifact_key",
        "node_count",
        "edge_count",
        "materialized_at",
    ] {
        assert!(object.contains_key(key), "missing compact field {key}");
    }
    assert_eq!(object["node_count"], 2);
    assert_eq!(object["edge_count"], 1);
    assert!(!object.contains_key("node_ids"));
    assert!(!object.contains_key("edge_ids"));
    assert!(!object.contains_key("node_types"));
    assert!(!object.contains_key("edge_types"));
}

#[test]
fn v4_manifest_remains_readable_for_one_upgrade_rebuild() {
    let manifest: NativeManifest = serde_json::from_str(
        r#"{
                "schema_version": 4,
                "ontology": "code_ontology_v1",
                "parser_version": "native-test",
                "graph_build_digest": "legacy-digest",
                "files": {
                    "src/lib.rs": {
                        "path": "src/lib.rs",
                        "content_hash": "hash",
                        "language": "rust",
                        "partition_id": "partition",
                        "artifact_key": "artifact",
                        "node_ids": ["node:1"],
                        "edge_ids": [],
                        "node_types": {"node:1": "File"},
                        "edge_types": {},
                        "materialized_at": "unix:0"
                    }
                }
            }"#,
    )
    .unwrap();

    assert_eq!(manifest.schema_version, 4);
    assert_eq!(manifest.files["src/lib.rs"].node_ids, ["node:1"]);
    assert_eq!(manifest.files["src/lib.rs"].node_count, 0);
}

#[test]
fn compact_manifest_entry_retains_counts_without_row_identity_vectors() {
    let entry = compact_entry("Function", "Calls");

    assert_eq!(entry.node_count, 2);
    assert_eq!(entry.edge_count, 1);
    assert!(entry.node_ids.is_empty());
    assert!(entry.edge_ids.is_empty());
    assert!(entry.node_types.is_empty());
    assert!(entry.edge_types.is_empty());
}

#[test]
fn graph_build_digest_tracks_output_shaping_inputs_but_not_atomic_rebuild() {
    let request: NativeSyntaxMaterializationRequest =
        serde_json::from_str(&request_json("")).unwrap();
    let profiles = crate::profiles::built_in_profiles();
    let key = |language: &str, source, grammar| {
        let profile = profiles.iter().find(|p| p.language == language).unwrap();
        crate::tree_codec::TreeCodec::new(profile, [grammar; 32])
            .unwrap()
            .key([source; 32])
    };
    let baseline = key("rust", 1, 2);
    assert_ne!(baseline, key("rust", 0, 2));
    assert_ne!(baseline, key("rust", 1, 3));
    assert_ne!(baseline, key("python", 1, 2));
    let mut legacy = serde_json::to_value(&request).unwrap();
    for option in [
        "include_fts",
        "schema_statements",
        "ontology_schema",
        "profiles",
        "atomic_rebuild",
    ] {
        legacy[option] = serde_json::json!(true);
    }
    let stripped: NativeSyntaxMaterializationRequest = serde_json::from_value(legacy).unwrap();
    assert_eq!(
        serde_json::to_value(request).unwrap(),
        serde_json::to_value(stripped).unwrap()
    );
}

#[test]
fn retired_semantic_request_keys_do_not_change_native_build_digest() {
    let mut raw: serde_json::Value = serde_json::from_str(&request_json("")).unwrap();
    let parsed = |doc| serde_json::from_value::<NativeSyntaxMaterializationRequest>(doc).unwrap();
    let current = parsed(raw.clone());
    raw["semantic_enrichment"] = serde_json::json!(true);
    raw["semantic_provider_mode"] = serde_json::json!("remote");
    assert_eq!(
        serde_json::to_vec(&current).unwrap(),
        serde_json::to_vec(&parsed(raw)).unwrap()
    );
}

fn artifact_entry() -> ManifestEntry {
    ManifestEntry {
        partition_id: "partition".into(),
        ..super::manifest_entry("src/lib.rs", Some("artifact"))
    }
}

fn compact_entry(node: &str, edge: &str) -> ManifestEntry {
    ManifestEntry {
        node_ids: vec!["node:1".into(), "node:2".into()],
        edge_ids: vec!["edge:1".into()],
        node_types: BTreeMap::from([("node:1".into(), node.into())]),
        edge_types: BTreeMap::from([("edge:1".into(), edge.into())]),
        ..artifact_entry()
    }
    .compact()
}
