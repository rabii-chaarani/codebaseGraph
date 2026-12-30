use super::*;

pub(super) fn results(payload: &Value, limit: usize) -> Vec<GraphContextItem> {
    items(payload, payload.get("results"), limit)
}
pub(super) fn context(payload: &Value, limit: usize) -> Vec<GraphContextItem> {
    items(
        payload,
        payload.get("results").or_else(|| payload.get("context")),
        limit,
    )
}
fn items(payload: &Value, legacy: Option<&Value>, limit: usize) -> Vec<GraphContextItem> {
    if codebase_graph::api::syntax_v6() {
        return syntax_items(payload, limit);
    }
    bounded(legacy, limit).filter_map(translate_item).collect()
}

fn bounded(values: Option<&Value>, limit: usize) -> impl Iterator<Item = &Value> {
    values
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(limit)
}

fn syntax_items(payload: &Value, limit: usize) -> Vec<GraphContextItem> {
    bounded(payload.get("nodes"), limit)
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
                label: value["preview"].as_str().unwrap_or(kind).to_owned(),
                path: Some(id.path),
                summary: None,
            })
        })
        .collect()
}

fn translate_item(value: &Value) -> Option<GraphContextItem> {
    let id = value.get("id")?.as_str()?.to_string();
    let kind = value
        .get("type")
        .or_else(|| value.get("kind"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();
    let label = value.get("label")?.as_str()?.to_string();
    let path = value
        .get("path")
        .and_then(Value::as_str)
        .filter(|path| paths::is_safe_relative_path(path))
        .map(ToOwned::to_owned);
    let summary = value
        .get("summary")
        .and_then(Value::as_str)
        .map(|text| truncate(text, MAX_SUMMARY_CHARS));
    Some(GraphContextItem {
        id,
        kind,
        label,
        path,
        summary,
    })
}

fn truncate(text: &str, max_chars: usize) -> String {
    let mut output = text.chars().take(max_chars).collect::<String>();
    if text.chars().count() > max_chars {
        output.push('…');
    }
    output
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
