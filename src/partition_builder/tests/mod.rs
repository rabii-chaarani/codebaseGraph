use super::*;
use serde_json::json;

pub(crate) fn sample_partition() -> GraphPartition {
    GraphPartition {
        entry: ManifestEntry {
            path: "src/lib.rs".to_string(),
            content_hash: "content-hash".to_string(),
            language: "rust".to_string(),
            partition_id: hash::partition_id("src/lib.rs"),
            artifact_key: None,
            node_ids: vec!["node:1".to_string()],
            edge_ids: vec!["edge:1".to_string()],
            node_types: BTreeMap::from([("node:1".to_string(), "Function".to_string())]),
            edge_types: BTreeMap::from([("edge:1".to_string(), "Calls".to_string())]),
            node_count: 1,
            edge_count: 1,
            materialized_at: "unix:0".to_string(),
        },
        nodes: vec![GraphNodeRow {
            grammar_version: None,
            path: "src/lib.rs".into(),
            metadata: json!({"kind":"function"}),
            ..syntax_materializer::example_node()
        }],
        edges: vec![GraphEdgeRow {
            confidence: 0.95,
            field_name: None,
            child_index: None,
            metadata: json!({"kind":"call"}),
            ..syntax_materializer::example_edge()
        }],
    }
}

#[test]
fn graph_partition_roundtrips_through_json() {
    let mut partition = sample_partition();
    partition.set_artifact_key("artifact-key");
    partition.entry.content_hash = "hash".into();
    partition.edges[0].confidence = 0.9;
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
