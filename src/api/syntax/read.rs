use super::*;
use crate::error::NativeError;
fn failure(error: NativeError) -> ApiError {
    ApiError::new("syntax_read_failed", error.to_string())
}
mod health;
mod offline;
mod query;
mod semantic;
mod store;
mod traversal;
pub(crate) use store::{checked_store, store};
pub(super) fn run(id: &str, args: &Value, root: &Path) -> Result<Value> {
    let dir = checked_store(root)?;
    if !dir.join("active").try_exists().map_err(invalid)? {
        return store::missing(id);
    }
    let snap = SyntaxSnapshot::open(&dir).map_err(failure)?;
    let limit = args["limit"].as_u64().map(|n| n as usize);
    match id {
        "impact" | "references" | "resolve" | "calls" => semantic::run(&snap, args, id),
        "health" => health::health(&snap, root),
        "query" => query::query(&snap, root, args, limit.unwrap_or(100)),
        "context" => offline::context(&snap, args, limit.unwrap_or(3)),
        _ => offline::search(&snap, args, limit.unwrap_or(3)),
    }
}
