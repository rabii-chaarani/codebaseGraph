use super::*;
pub(super) fn request(id: &str, args: &Value) -> Result<()> {
    let op = descriptors()
        .find(|d| d.id == id)
        .ok_or_else(|| ApiError::new("unsupported_operation", id))?;
    let schema = (op.request_schema)();
    for (key, value) in args
        .as_object()
        .ok_or_else(|| invalid("expected an argument object"))?
    {
        if !valid(key, value, &schema[key]) {
            return Err(invalid(format!("unknown or invalid {key} for {id}")));
        }
    }
    for key in op.required_fields() {
        string(args, key)?;
    }
    match id {
        "search"
            if ["query", "label", "path", "kind"]
                .iter()
                .all(|k| args[k].is_null()) =>
        {
            Err(invalid("provide at least one syntax filter"))
        }
        "context" => context(args),
        _ => Ok(()),
    }
}
fn valid(key: &str, v: &Value, s: &Value) -> bool {
    match key {
        "output_format" => return matches!(v.as_str(), Some("block" | "json")),
        "include_structured_content" => return v.is_boolean(),
        _ => (),
    }
    if s["enum"]
        .as_array()
        .is_some_and(|options| !options.contains(v))
    {
        return false;
    }
    match s["type"].as_str() {
        Some("string") => v.as_str().is_some_and(|t| !t.trim().is_empty()),
        Some("integer") => v.as_u64().is_some_and(|n| {
            n >= s["minimum"].as_u64().unwrap_or(0)
                && n <= s["maximum"].as_u64().unwrap_or(usize::MAX as u64)
        }),
        Some("object") => v.is_object(),
        _ => false,
    }
}
fn context(args: &Value) -> Result<()> {
    match (args.get("node_id"), args.get("path"), args.get("byte")) {
        (Some(id), None, None) => serde_json::from_value::<SyntaxNodeId>(id.clone())
            .map(drop)
            .map_err(invalid),
        (None, Some(_), Some(_)) if args.get("relation").is_none() => Ok(()),
        _ => Err(invalid(
            "provide node_id with optional relation, or path and byte",
        )),
    }
}
