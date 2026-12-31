use super::*;
pub(super) fn context(args: &Value) -> Result<()> {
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
