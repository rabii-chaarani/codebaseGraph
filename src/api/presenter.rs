use crate::api::contracts::{OperationResponse, OutputFormat};
#[path = "presentation_support.rs"]
mod support;
use self::support::{serialize_plan_block, serialize_uninstall_block};
pub(crate) use support::block_value;
fn present_block(operation: &str, payload: &serde_json::Value) -> String {
    match operation {
        "plan" => serialize_plan_block(payload),
        "uninstall" => serialize_uninstall_block(payload),
        _ => serde_json::to_string_pretty(payload).unwrap_or_default(),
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
