use super::*;

pub(super) fn build(
    edge_type: &str,
    source_id: &str,
    target_id: &str,
    kind: &str,
    metadata: Map<String, Value>,
) -> GraphEdgeRow {
    let canonical_key = format!("{}|{}|{}|{}", edge_type, source_id, target_id, kind);
    let edge_metadata = properties(&canonical_key, metadata);
    GraphEdgeRow {
        id: graph_id("edge", &canonical_key),
        edge_type: edge_type.to_string(),
        source_id: source_id.to_string(),
        target_id: target_id.to_string(),
        kind: kind.to_string(),
        confidence: 1.0,
        field_name: None,
        child_index: None,
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        metadata: Value::Object(edge_metadata),
    }
}
fn properties(canonical_key: &str, metadata: Map<String, Value>) -> Map<String, Value> {
    let mut edge_metadata = empty_metadata();
    edge_metadata.insert(
        "canonical_key".to_string(),
        Value::String(canonical_key.to_owned()),
    );
    for (key, value) in metadata {
        edge_metadata.insert(key, value);
    }
    edge_metadata
}
