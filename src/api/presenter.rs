mod catalog;
use crate::api::contracts::{OperationResponse, OutputFormat};
#[path = "presentation_support.rs"]
mod support;
use self::support::{
    serialize_architecture_queries_block, serialize_context_block, serialize_health_block,
    serialize_plan_block, serialize_query_block, serialize_query_helpers_block,
    serialize_schema_block, serialize_search_block, serialize_syntax_block,
    serialize_uninstall_block,
};
pub(crate) use support::block_value;

fn context_block(payload: &serde_json::Value) -> String {
    if payload.get("context").is_some() {
        serialize_context_block(payload)
    } else {
        serialize_search_block(payload)
    }
}
fn present_block(operation: &str, payload: &serde_json::Value) -> String {
    match operation {
        "health" => serialize_health_block(payload),
        "search" => serialize_search_block(payload),
        "context" => context_block(payload),
        "query" => serialize_query_block(payload),
        "plan" => serialize_plan_block(payload),
        _ => catalog::render(operation, payload),
    }
}
pub fn present_operation_response(
    mut response: OperationResponse,
    output_format: OutputFormat,
) -> OperationResponse {
    response.output_format = output_format;
    if output_format == OutputFormat::Block {
        let text = present_block(&response.operation, &response.payload);
        response.payload = serde_json::json!({
            "text": text,
            "structured": response.payload,
        });
    }
    response
}

#[cfg(test)]
mod tests;
