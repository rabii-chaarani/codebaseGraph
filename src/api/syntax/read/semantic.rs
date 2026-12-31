use super::*;
pub(super) fn run(s: &SyntaxSnapshot, args: &Value, operation: &str) -> Result<Value> {
    let id;
    let target = if let Some(value) = args.get("node_id") {
        id = serde_json::from_value(value.clone()).map_err(invalid)?;
        SemanticTarget::Node(&id)
    } else {
        let byte = args["byte"]
            .as_u64()
            .ok_or_else(|| invalid("missing byte"))?;
        SemanticTarget::Byte {
            path: string(args, "path")?,
            byte: usize::try_from(byte).map_err(invalid)?,
        }
    };
    let mut response = match operation {
        "impact" | "references" | "calls" => super::traversal::run(s, target, args, operation)?,
        _ => json!(resolve_symbol(s, target).map_err(failure)?),
    };
    response["generation"] = json!(crate::hash::hex_lower(&s.generation()));
    Ok(response)
}
