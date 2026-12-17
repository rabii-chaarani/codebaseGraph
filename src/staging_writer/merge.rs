use super::rows::{EdgeStagedRow, NodeStagedRow};
use serde_json::Value;

mod fields;
mod metadata;
use fields::{merge_optional_i64, merge_optional_string, merge_string};
use metadata::merge_value;
pub(super) fn merge_node_value(existing: &mut NodeStagedRow, incoming: NodeStagedRow) {
    merge_string(&mut existing.id, incoming.id);
    merge_string(&mut existing.label, incoming.label);
    merge_string(&mut existing.kind, incoming.kind);
    merge_string(&mut existing.language, incoming.language);
    merge_optional_string(&mut existing.grammar_version, incoming.grammar_version);
    merge_string(&mut existing.path, incoming.path);
    merge_string(&mut existing.qualified_name, incoming.qualified_name);
    merge_string(&mut existing.scope_id, incoming.scope_id);
    merge_optional_i64(&mut existing.line_start, incoming.line_start);
    merge_optional_i64(&mut existing.line_end, incoming.line_end);
    merge_optional_i64(&mut existing.byte_start, incoming.byte_start);
    merge_optional_i64(&mut existing.byte_end, incoming.byte_end);
    merge_string(
        &mut existing.tree_sitter_node_type,
        incoming.tree_sitter_node_type,
    );
    merge_string(&mut existing.capture_name, incoming.capture_name);
    merge_string(&mut existing.summary, incoming.summary);
    merge_value(&mut existing.metadata, incoming.metadata);
    merge_optional_string(&mut existing.content_hash, incoming.content_hash);
}

pub(super) fn merge_edge_value(existing: &mut EdgeStagedRow, incoming: EdgeStagedRow) {
    merge_string(&mut existing.id, incoming.id);
    merge_string(&mut existing.kind, incoming.kind);
    merge_string(&mut existing.source_id, incoming.source_id);
    merge_string(&mut existing.target_id, incoming.target_id);
    if (existing.confidence - 1.0).abs() < f64::EPSILON
        && (incoming.confidence - 1.0).abs() >= f64::EPSILON
    {
        existing.confidence = incoming.confidence;
    }
    merge_optional_string(&mut existing.field_name, incoming.field_name);
    merge_optional_i64(&mut existing.child_index, incoming.child_index);
    merge_optional_i64(&mut existing.line_start, incoming.line_start);
    merge_optional_i64(&mut existing.line_end, incoming.line_end);
    merge_optional_i64(&mut existing.byte_start, incoming.byte_start);
    merge_optional_i64(&mut existing.byte_end, incoming.byte_end);
    merge_value(&mut existing.metadata, incoming.metadata);
}

#[cfg(test)]
#[test]
fn merge_preserves_false_and_zero_but_replaces_empty_metadata() {
    for mut value in [Value::Bool(false), Value::from(0)] {
        let initial = value.clone();
        metadata::merge_value(&mut value, Value::from(1));
        assert_eq!(value, initial);
    }
    let mut empty = serde_json::json!({});
    metadata::merge_value(&mut empty, Value::from(1));
    assert_eq!(empty, 1);
}
