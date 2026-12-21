use super::{lifecycle, OperationHandler};
use crate::api::core::handlers::{
    handle_catalog, handle_context, handle_health, handle_materialize, handle_plan, handle_query,
    handle_search,
};
pub(super) fn handler(id: &str) -> OperationHandler {
    match id {
        "health" => handle_health,
        "search" => handle_search,
        "context" | "change_impact" => handle_context,
        "query" => handle_query,
        "materialize" => handle_materialize,
        "plan" => handle_plan,
        "schema" | "syntax" | "query-helpers" | "architecture-queries" => handle_catalog,
        _ => lifecycle::handler(id),
    }
}
