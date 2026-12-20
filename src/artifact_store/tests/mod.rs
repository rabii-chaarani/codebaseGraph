use crate::storage::{
    layout::{create_fresh_reference_root, managed::ManagedLayout},
    locks::{open_locked, LockMode, LockedFile},
    maintenance::lifecycle::ownership::{initialize_fresh_reference_domain, ReferenceDomain},
};
mod cache;
mod origin;

use super::envelope::partition_payload_sha256;
use super::keys::hex_lower;
use super::ArtifactStore;
use crate::hash;
use crate::partition_builder::GraphPartition;
use crate::protocol::{
    CaptureMapping, LanguageProfile, ManifestEntry, NativeSyntaxMaterializationRequest,
    OntologyRelationType, OntologySchema, SourceSnapshot,
};
use crate::syntax_materializer::{GraphEdgeRow, GraphNodeRow};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::test_paths::unique_temp_dir;

fn sample_profile() -> LanguageProfile {
    LanguageProfile {
        language: "rust".to_string(),
        suffixes: vec![".rs".to_string()],
        grammar_package: "tree_sitter_rust".to_string(),
        grammar_version: "tree_sitter_rust@0.24.2".to_string(),
        root_node_types: vec!["source_file".to_string()],
        capture_mappings: vec![CaptureMapping {
            capture_name: "definition.function".to_string(),
            parser_node_types: vec!["function_item".to_string()],
            target_node_type: "Function".to_string(),
            relation_types: vec!["Contains".to_string()],
            context_rule: String::new(),
            construct: String::new(),
        }],
    }
}

fn sample_request() -> NativeSyntaxMaterializationRequest {
    NativeSyntaxMaterializationRequest {
        source_root: "/repo".to_string(),
        repository_label: "repo".to_string(),
        mode: "changed".to_string(),
        parser_version: "native-1".to_string(),
        manifest_schema_version: 1,
        ontology: "code_ontology_v1".to_string(),
        ontology_schema: OntologySchema {
            relation_types: vec![OntologyRelationType {
                name: "Calls".to_string(),
                source_types: vec!["Function".to_string()],
                target_types: vec!["Function".to_string()],
            }],
        },
        previous_manifest: None,
        profiles: vec![sample_profile()],
        excluded_parts: Vec::new(),
        include_patterns: Vec::new(),
        exclude_patterns: Vec::new(),
        ignore_patterns: Vec::new(),
        candidate_paths: Vec::new(),
        artifact_root: String::new(),
        db_path: "/repo/.codebaseGraph/graph.ldb".to_string(),
        include_fts: true,
        schema_statements: Vec::new(),
        staging_dir: "/repo/.codebaseGraph/staging".to_string(),
        atomic_rebuild: false,
        strict: false,
        parallel: true,
        spill_chunk_mib: 32,
        max_parallelism: 2,
        progress: false,
    }
}

fn sample_snapshot() -> SourceSnapshot {
    SourceSnapshot {
        path: "src/lib.rs".to_string(),
        absolute_path: "/repo/src/lib.rs".to_string(),
        content_hash: "content-hash".to_string(),
        language: Some("rust".to_string()),
        byte_len: 0,
        source: None,
    }
}

fn sample_partition() -> GraphPartition {
    let nodes = vec![GraphNodeRow {
        id: "node:1".to_string(),
        table: "Function".to_string(),
        label: "main".to_string(),
        kind: "definition.function".to_string(),
        language: "rust".to_string(),
        grammar_version: None,
        path: "src/lib.rs".to_string(),
        qualified_name: "crate::main".to_string(),
        scope_id: "scope:root".to_string(),
        line_start: Some(1),
        line_end: Some(3),
        byte_start: Some(0),
        byte_end: Some(42),
        tree_sitter_node_type: "function_item".to_string(),
        capture_name: "definition.function".to_string(),
        summary: "fn main()".to_string(),
        metadata: json!({"kind":"function"}),
    }];
    let edges = vec![GraphEdgeRow {
        id: "edge:1".to_string(),
        edge_type: "Calls".to_string(),
        source_id: "node:1".to_string(),
        target_id: "node:2".to_string(),
        kind: "reference.call".to_string(),
        confidence: 0.95,
        field_name: None,
        child_index: None,
        line_start: Some(2),
        line_end: Some(2),
        byte_start: Some(10),
        byte_end: Some(18),
        metadata: json!({"kind":"call"}),
    }];
    GraphPartition {
        entry: ManifestEntry {
            path: "src/lib.rs".to_string(),
            content_hash: "content-hash".to_string(),
            language: "rust".to_string(),
            partition_id: hash::partition_id("src/lib.rs"),
            artifact_key: None,
            node_ids: nodes.iter().map(|node| node.id.clone()).collect(),
            edge_ids: edges.iter().map(|edge| edge.id.clone()).collect(),
            node_types: nodes
                .iter()
                .map(|node| (node.id.clone(), node.table.clone()))
                .collect(),
            edge_types: edges
                .iter()
                .map(|edge| (edge.id.clone(), edge.edge_type.clone()))
                .collect(),
            node_count: nodes.len(),
            edge_count: edges.len(),
            materialized_at: "unix:0".to_string(),
        },
        nodes,
        edges,
    }
}

fn sample_partition_for_key(artifact_key: &str) -> GraphPartition {
    let mut partition = sample_partition();
    partition.set_artifact_key(artifact_key.to_string());
    partition
}

#[test]
fn artifact_key_changes_when_inputs_change() {
    let request = sample_request();
    let snapshot = sample_snapshot();
    let profile = request.profiles.first().unwrap();
    let baseline = ArtifactStore::key_for_request(&request, &snapshot, Some(profile)).unwrap();

    let mut changed_snapshot = snapshot.clone();
    changed_snapshot.path = "src/renamed.rs".to_string();
    assert_ne!(
        baseline,
        ArtifactStore::key_for_request(&request, &changed_snapshot, Some(profile)).unwrap()
    );

    let mut changed_snapshot = snapshot.clone();
    changed_snapshot.content_hash = "other-hash".to_string();
    assert_ne!(
        baseline,
        ArtifactStore::key_for_request(&request, &changed_snapshot, Some(profile)).unwrap()
    );

    let mut changed_snapshot = snapshot.clone();
    changed_snapshot.language = Some("python".to_string());
    assert_ne!(
        baseline,
        ArtifactStore::key_for_request(&request, &changed_snapshot, Some(profile)).unwrap()
    );

    let mut changed_request = sample_request();
    changed_request.parser_version = "native-2".to_string();
    assert_ne!(
        baseline,
        ArtifactStore::key_for_request(&changed_request, &snapshot, Some(profile)).unwrap()
    );

    let mut changed_request = sample_request();
    changed_request.ontology = "code_ontology_v2".to_string();
    assert_ne!(
        baseline,
        ArtifactStore::key_for_request(&changed_request, &snapshot, Some(profile)).unwrap()
    );

    let mut changed_request = sample_request();
    changed_request
        .ontology_schema
        .relation_types
        .push(OntologyRelationType {
            name: "Contains".to_string(),
            source_types: vec!["File".to_string()],
            target_types: vec!["Function".to_string()],
        });
    assert_ne!(
        baseline,
        ArtifactStore::key_for_request(&changed_request, &snapshot, Some(profile)).unwrap()
    );

    let mut changed_profile = profile.clone();
    changed_profile.capture_mappings.push(CaptureMapping {
        capture_name: "definition.struct".to_string(),
        parser_node_types: vec!["struct_item".to_string()],
        target_node_type: "Class".to_string(),
        relation_types: Vec::new(),
        context_rule: String::new(),
        construct: String::new(),
    });
    assert_ne!(
        baseline,
        ArtifactStore::key_for_request(&request, &snapshot, Some(&changed_profile)).unwrap()
    );
}

#[test]
fn streaming_partition_checksum_matches_the_legacy_canonical_payload() {
    let partition = sample_partition();
    let legacy_payload = serde_json::to_vec(&partition).unwrap();
    let legacy_checksum = hex_lower(Sha256::digest(legacy_payload).as_ref());

    assert_eq!(
        partition_payload_sha256(&partition).unwrap(),
        legacy_checksum
    );
}

fn initialize_domain(layout: &ManagedLayout) -> (ReferenceDomain, LockedFile) {
    let fresh = create_fresh_reference_root(layout.storage_root())
        .unwrap()
        .unwrap();
    layout.ensure_roots().unwrap();
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let domain = ReferenceDomain::managed(layout).unwrap();
    assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    (domain, writer)
}
