use super::*;
pub(super) fn tree_sitter_node_types(profile: &LanguageProfile) -> Result<Vec<Value>, String> {
    let source = grammar_node_types(profile)
        .ok_or_else(|| unsupported_syntax_language(&profile.language))?;
    let mut node_types = serde_json::from_str::<Vec<Value>>(source).map_err(|error| {
        format!(
            "failed to parse node metadata for syntax language {}: {error}",
            profile.language
        )
    })?;
    node_types.retain(|node| node.get("named").and_then(Value::as_bool) == Some(true));
    node_types.sort_by(|left, right| node_type_name(left).cmp(node_type_name(right)));
    Ok(node_types)
}

pub(super) fn markdown_node_types() -> Vec<Value> {
    vec![
        json!({"type": "DocumentationChunk", "named": true, "fields": {}}),
        json!({"type": "DocumentationSource", "named": true, "fields": {}}),
        json!({
            "type": "Module",
            "named": true,
            "fields": {},
            "children": {
                "multiple": true,
                "required": false,
                "types": [
                    {"type": "DocumentationChunk", "named": true},
                    {"type": "DocumentationSource", "named": true}
                ]
            }
        }),
    ]
}

fn node_type_name(node: &Value) -> &str {
    node.get("type").and_then(Value::as_str).unwrap_or_default()
}
