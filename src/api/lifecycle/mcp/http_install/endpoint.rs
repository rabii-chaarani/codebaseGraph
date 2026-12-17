use super::*;
pub(super) fn endpoint_json(
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
) -> serde_json::Value {
    match endpoint {
        McpEndpointDescriptor::Stdio { .. } => descriptor.as_json(),
        McpEndpointDescriptor::StreamableHttp { url, headers } => json!({
            "name": descriptor.name,
            "transport": "streamable_http",
            "url": url,
            "headers": headers,
            "repo_root": descriptor.repo_root,
            "setup_config_path": descriptor.setup_config_path,
            "tool_policy": descriptor.tool_policy,
        }),
    }
}
