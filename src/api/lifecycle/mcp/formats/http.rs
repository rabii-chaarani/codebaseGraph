use super::*;
pub(in crate::api::lifecycle) fn render_client_http_config(
    adapter: &str,
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    endpoint: &McpEndpointDescriptor,
    legacy_server_names: &[String],
) -> Result<RenderedNativeConfig, String> {
    let McpEndpointDescriptor::StreamableHttp { url, headers } = endpoint else {
        return Err("HTTP renderer requires a Streamable HTTP endpoint".to_string());
    };
    let rendered = match adapter {
        "codex" => render_codex_http_config(existing, descriptor, url, headers),
        "hermes" => render_hermes_http_config(existing, descriptor, url),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            render_json_http_config(adapter, existing, descriptor, url, headers)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }?;
    cleanup::apply(adapter, descriptor, legacy_server_names, rendered)
}
