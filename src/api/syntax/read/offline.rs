use super::*;
pub(super) fn search(s: &SyntaxSnapshot, a: &Value, limit: usize) -> Result<Value> {
    let filters = SyntaxSearch {
        keyword: a["query"].as_str(),
        label: a["label"].as_str(),
        kind: a["kind"].as_str(),
        path: a["path"].as_str(),
    };
    Ok(json!(syntax_search(s, filters, limit).map_err(failure)?))
}
pub(super) fn context(s: &SyntaxSnapshot, a: &Value, limit: usize) -> Result<Value> {
    if let Some(id) = a.get("node_id") {
        let id = serde_json::from_value(id.clone()).map_err(invalid)?;
        let relation = a
            .get("relation")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(invalid)?
            .unwrap_or(SyntaxRelation::Current);
        return Ok(json!(
            syntax_context(s, &id, relation, limit).map_err(failure)?
        ));
    }
    let byte = a["byte"].as_u64().ok_or_else(|| invalid("missing byte"))?;
    let hit = syntax_enclosing(s, string(a, "path")?, byte as usize).map_err(failure)?;
    Ok(json!({"nodes":hit.into_iter().collect::<Vec<_>>(),"truncated":false}))
}
