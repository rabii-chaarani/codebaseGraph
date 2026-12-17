use super::*;
pub(super) fn rename_http_client_registration(
    adapter: &str,
    existing: &str,
    source_name: &str,
    destination_name: &str,
) -> Result<RenamedNativeConfig, String> {
    match adapter {
        "codex" => toml_move::rename(existing, source_name, destination_name),
        "hermes" => yaml_move::rename(existing, source_name, destination_name),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            json_move::rename(adapter, existing, source_name, destination_name)
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }
}
pub(super) fn conflict(source_name: &str, destination_name: &str) -> String {
    format!("refusing to rename MCP server {source_name}: destination {destination_name} has a different endpoint")
}
pub(super) fn result(text: String, action: &str) -> RenamedNativeConfig {
    RenamedNativeConfig {
        text,
        action: action.into(),
        registration: None,
    }
}
