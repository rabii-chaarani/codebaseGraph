use super::*;
use api::{OkfWikiApi, WikiOperationExecutor, WikiOperationRequest};
/// Converts one declared MCP tool call into one typed public API dispatch.
pub fn dispatch_api<E>(
    api: &OkfWikiApi<E>,
    tool_name: &str,
    arguments: &Value,
) -> Result<TransportPayload, TransportError>
where
    E: WikiOperationExecutor,
{
    let request = request_for_tool(tool_name, arguments)?;
    let response = api
        .execute_operation(&request)
        .map_err(|error| TransportError {
            code: error.code,
            message: error.message,
            details: error.details,
            retryable: error.retryable,
        })?;
    let structured = serde_json::to_value(&response)
        .map_err(|_| TransportError::new("invalid_request", "response could not be serialized"))?;
    let text = serde_json::to_string(&response)
        .map_err(|_| TransportError::new("invalid_request", "response could not be serialized"))?;
    Ok(TransportPayload::structured(text, structured))
}

fn request_for_tool(
    tool_name: &str,
    arguments: &Value,
) -> Result<WikiOperationRequest, TransportError> {
    let descriptor = tools::lookup(tool_name)?;
    let mut arguments = arguments.clone();
    if let Some(object) = arguments.as_object_mut() {
        object.remove("include_structured_content");
    }
    serde_json::from_value(json!({"operation":descriptor.id,"request":arguments}))
        .map_err(|_| TransportError::new("invalid_request", "tool arguments are invalid"))
}
