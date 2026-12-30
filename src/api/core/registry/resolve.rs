use super::{lifecycle, OperationHandler};
use crate::api::core::handlers::handle_plan;
pub(super) fn handler(id: &str) -> OperationHandler {
    match id {
        "plan" => handle_plan,
        _ => lifecycle::handler(id),
    }
}
