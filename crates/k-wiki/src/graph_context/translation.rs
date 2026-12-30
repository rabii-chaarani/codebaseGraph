use super::*;

pub(super) fn syntax_items(payload: &Value, limit: usize) -> Vec<GraphContextItem> {
    payload
        .get("nodes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(limit)
        .filter_map(|value| {
            let id: codebase_graph::api::SyntaxNodeId =
                serde_json::from_value(value.get("id")?.clone()).ok()?;
            if !paths::is_safe_relative_path(&id.path) {
                return None;
            }
            let kind = value.get("kind")?.as_str()?;
            Some(GraphContextItem {
                id: serde_json::to_string(&id).ok()?,
                kind: kind.to_owned(),
                label: value["preview"]
                    .as_str()
                    .unwrap_or(kind)
                    .chars()
                    .take(MAX_PREVIEW_CHARS)
                    .collect(),
                path: Some(id.path),
                summary: None,
            })
        })
        .collect()
}

#[test]
fn syntax_adapter_preserves_path_bound_ids_and_rejects_path_leaks() {
    use serde_json::json;
    let id = json!({"path":"src/λ.rs", "tree_key":"abc", "ordinal":3});
    let leaf = json!({"id":id, "kind":"identifier", "preview":"handler"});
    let mut parent = leaf.clone();
    parent["kind"] = json!("function_item");
    parent["id"]["ordinal"] = json!(1);
    parent["preview"] = Value::Null;
    let mut unsafe_node = leaf.clone();
    unsafe_node["id"]["path"] = json!("../secret.rs");
    let payload = json!({"nodes":[leaf, parent, unsafe_node], "truncated":false});
    let items = syntax_items(&payload, 3);
    assert_eq!(items.len(), 2);
    assert_eq!(serde_json::from_str::<Value>(&items[0].id).unwrap(), id);
    assert_eq!(items[0].label, "handler");
    assert_eq!(items[0].path.as_deref(), Some("src/λ.rs"));
    assert_eq!(items[1].label, "function_item");
    assert_eq!(syntax_items(&payload, 1).len(), 1);
}
