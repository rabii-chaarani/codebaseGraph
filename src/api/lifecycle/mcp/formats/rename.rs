use super::*;
pub(in crate::api::lifecycle::mcp) fn rename_client_registration(
    adapter: &str,
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    if inspect_client_endpoint_registration(adapter, existing, source_name)?
        .as_ref()
        .is_some_and(|entry| entry.transport == "streamable_http")
    {
        return rename_http_client_registration(adapter, existing, source_name, destination_name);
    }
    match adapter {
        "codex" => rename_codex_registration(existing, source_name, destination_name),
        "hermes" => rename_hermes_registration(existing, source_name, destination_name),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            rename_json_registration(adapter, existing, source_name, destination_name)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }
}
