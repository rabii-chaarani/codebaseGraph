use super::*;
pub(in crate::api::lifecycle::mcp) fn render_client_config(
    adapter: &str,
    existing: Option<&str>,
    descriptor: &McpServerDescriptor,
    existing_entry_policy: McpExistingEntryPolicy,
    legacy_server_names: &[String],
) -> Result<RenderedNativeConfig, String> {
    let rendered = match adapter {
        "codex" => render_codex_config(existing, descriptor, existing_entry_policy),
        "hermes" => render_hermes_config(existing, descriptor, existing_entry_policy),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            render_json_config(adapter, existing, descriptor, existing_entry_policy)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }?;
    cleanup::apply(adapter, descriptor, legacy_server_names, rendered)
}
