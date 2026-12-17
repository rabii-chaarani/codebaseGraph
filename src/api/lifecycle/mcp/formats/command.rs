use super::*;
pub(super) fn inspect_client_registration(
    adapter: &str,
    existing: &str,
    server_name: &str,
) -> Result<Option<ManagedStdioEntry>, String> {
    match adapter {
        "codex" => find_toml_block(existing, server_name)
            .map(|block| parse_toml_stdio_entry(&block))
            .transpose(),
        "hermes" => parse_hermes_managed_entries(existing)
            .map(|(entries, _)| entries.get(server_name).cloned()),
        "claude" | "claude-project" | "lmstudio" | "github-copilot" | "openclaw" | "generic" => {
            let payload = lookup::read(existing)?;
            let root_path = json_adapter_root_path(adapter);
            let Some(container) = json_container(&payload, &root_path)? else {
                return Ok(None);
            };
            container
                .get(server_name)
                .map(parse_json_stdio_entry)
                .transpose()
        }
        other => Err(format!("Unsupported MCP client adapter: {other}")),
    }
}
