use super::*;
fn resolve(tool_name: &str) -> Result<OperationDescriptor, ApiError> {
    CodebaseGraphApi::new()
        .resolve_mcp_operation(tool_name)
        .ok_or_else(|| {
            ApiError::new(
                "unknown_tool",
                format!("Unknown codebaseGraph MCP tool: {tool_name}"),
            )
        })
}
pub(in crate::adapters) fn mcp_tool_payload_with_context(
    tool_name: &str,
    arguments: &serde_json::Value,
    options: &McpServeOptions,
    output_format: OutputFormat,
    execution_context: ExecutionContext,
) -> Result<OperationResponse, ApiError> {
    let operation = resolve(tool_name)?;
    let invocation = OperationInvocation {
        repo: options.repo_selector(),
        arguments: arguments.clone(),
        output_format,
    };
    match options.api.as_ref() {
        Some(api)
            if execution_context.deadline.is_none()
                || !matches!(operation.id, "health" | "search" | "query" | "context") =>
        {
            api.execute_invocation(operation.id, &invocation)
        }
        Some(api) => {
            api.execute_invocation_with_context(operation.id, &invocation, execution_context)
        }
        None => {
            execution_context.remaining()?;
            CodebaseGraphApi::new().execute_invocation(operation.id, &invocation)
        }
    }
}
