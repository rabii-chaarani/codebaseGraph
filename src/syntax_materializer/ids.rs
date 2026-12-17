use crate::syntax_materializer::GraphNodeRow;
use serde_json::{Map, Value};

mod categories;
mod names;
pub(super) use categories::*;
pub(super) use names::*;
pub(super) fn graph_id(prefix: &str, value: &str) -> String {
    format!(
        "{}:{}",
        prefix,
        crate::hash::sha1_prefix_hex(value.as_bytes())
    )
}

pub(super) fn stable_optional_i64(value: Option<i64>) -> String {
    value
        .map(|item| item.to_string())
        .unwrap_or_else(|| "None".to_string())
}

pub(super) fn empty_metadata() -> Map<String, Value> {
    Map::new()
}

#[cfg(test)]
#[test]
fn graph_ids_use_stable_digest_prefix() {
    let value = "a".repeat(56);
    assert_eq!(
        crate::hash::sha1_prefix_hex(value.as_bytes()),
        "c2db330f6083854c99d4"
    );
    assert_eq!(graph_id("File", &value), "File:c2db330f6083854c99d4");
}

pub(super) fn imported_name(node: &GraphNodeRow) -> String {
    node.metadata
        .get("imported_name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

pub(super) fn symbol_key(label: &str) -> String {
    label.trim().to_lowercase()
}
