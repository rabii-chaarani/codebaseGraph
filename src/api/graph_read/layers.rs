use super::*;
pub(super) fn search_index_layer(index: &serde_json::Value) -> &str {
    match value_str(index, "layer") {
        "syntax" => "syntax",
        _ => "semantic",
    }
}

pub(super) fn search_layer_includes(requested_layer: &str, index_layer: &str) -> bool {
    requested_layer == "hybrid" || requested_layer == index_layer
}
pub(super) fn node_types(index: &serde_json::Value) -> impl Iterator<Item = &str> {
    index
        .get("node_types")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
}
