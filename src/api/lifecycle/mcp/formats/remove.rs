use super::*;
pub(in crate::api::lifecycle::mcp) fn remove_client_config(
    adapter: &str,
    existing: Option<&str>,
    server_name: &str,
) -> Result<RemovedNativeConfig, String> {
    match adapter {
        "codex" => remove_codex_config(existing, server_name),
        "hermes" => remove_hermes_config(existing, server_name),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            remove_json_config(adapter, existing, server_name)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }
}
