use super::{block::serialize_error_block, options::McpServeOptions};
use crate::api::ExecutionContext;
use crate::api::{
    ApiError, CodebaseGraphApi, OperationDescriptor, OperationInvocation, OperationResponse,
    OutputFormat,
};
use serde_json::json;
use serde_json::Map;

mod error;
mod invocation;
mod output;
mod spec;
pub(in crate::adapters) use error::mcp_tool_error_result;
pub(in crate::adapters) use spec::generate_mcp_specs;
#[cfg(test)]
pub(in crate::adapters) fn mcp_call_tool_result(
    tool_name: &str,
    arguments: &serde_json::Value,
    options: &McpServeOptions,
) -> Result<serde_json::Value, String> {
    mcp_call_tool_result_with_context(tool_name, arguments, options, ExecutionContext::default())
}

pub(in crate::adapters) fn mcp_call_tool_result_with_context(
    tool_name: &str,
    arguments: &serde_json::Value,
    options: &McpServeOptions,
    execution_context: ExecutionContext,
) -> Result<serde_json::Value, String> {
    let output_format = parse_output_format(arguments).map_err(|error| error.message)?;
    let response = invocation::mcp_tool_payload_with_context(
        tool_name,
        arguments,
        options,
        output_format,
        execution_context,
    );
    let include_structured = arguments
        .get("include_structured_content")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    match response {
        Ok(response) => output::success(response.payload, output_format, include_structured),
        Err(error) if tool_name.is_empty() || error.code == "unknown_tool" => Err(error.message),
        Err(error) => mcp_tool_error_result(tool_name, arguments, &error),
    }
}

fn parse_output_format(arguments: &serde_json::Value) -> Result<OutputFormat, ApiError> {
    match arguments
        .get("output_format")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("block")
    {
        "json" => Ok(OutputFormat::Typed),
        "block" => Ok(OutputFormat::Block),
        _ => Err(ApiError::new(
            "invalid_output_format",
            "graph tool output_format must be \"json\" or \"block\"",
        )),
    }
}

#[cfg(test)]
mod tests;
