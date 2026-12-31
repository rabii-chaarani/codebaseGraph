mod semantic;
use super::*;
mod fields;
mod target;
use fields::valid;
use target::context;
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
    semantic::check(id, args)?;
    match id {
        "search"
            if ["query", "label", "path", "kind"]
                .iter()
                .all(|k| args[k].is_null()) =>
        {
            Err(invalid("provide at least one syntax filter"))
        }
        "calls" | "impact" | "references" | "resolve" | "context" => context(args),
        _ => Ok(()),
    }
}
