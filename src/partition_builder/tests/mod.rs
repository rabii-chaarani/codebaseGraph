use super::*;
use serde_json::json;

#[test]
fn graph_partition_roundtrips_through_json() {
    let partition = GraphPartition {
        entry: ManifestEntry {
            path: "src/lib.rs".to_string(),
            content_hash: "hash".to_string(),
            language: "rust".to_string(),
            partition_id: hash::partition_id("src/lib.rs"),
            artifact_key: Some("artifact-key".to_string()),
            node_ids: vec!["node:1".to_string()],
            edge_ids: vec!["edge:1".to_string()],
            node_types: BTreeMap::from([("node:1".to_string(), "Function".to_string())]),
            edge_types: BTreeMap::from([("edge:1".to_string(), "Calls".to_string())]),
            node_count: 1,
            edge_count: 1,
            materialized_at: "unix:0".to_string(),
        },
        nodes: vec![GraphNodeRow {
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
        }],
        edges: vec![GraphEdgeRow {
            id: "edge:1".to_string(),
            edge_type: "Calls".to_string(),
            source_id: "node:1".to_string(),
            target_id: "node:2".to_string(),
            kind: "reference.call".to_string(),
            confidence: 0.9,
            field_name: None,
            child_index: None,
            line_start: Some(2),
            line_end: Some(2),
            byte_start: Some(10),
            byte_end: Some(18),
            metadata: json!({"kind":"call"}),
        }],
    };

    let encoded = serde_json::to_string(&partition).unwrap();
    let decoded: GraphPartition = serde_json::from_str(&encoded).unwrap();

    assert_eq!(decoded.entry.artifact_key.as_deref(), Some("artifact-key"));
    decoded.validate_raw_rows().unwrap();
}
#[test]
fn duplicate_ids_are_counted_and_keep_last_type() {
    let (ids, types) = row_index([("b", "first"), ("a", "only"), ("b", "last")]);
    assert_eq!(ids, ["a", "b", "b"]);
    assert_eq!(types["b"], "last");
}
