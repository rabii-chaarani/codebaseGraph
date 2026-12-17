use super::target::supported_mcp_clients;
pub(super) fn validate(client: &str, scope: &str) -> Result<(String, String), String> {
    let client = client.trim().to_ascii_lowercase();
    let scope = scope.trim().to_ascii_lowercase();
    if client != "all" && !supported_mcp_clients().contains(&client.as_str()) {
        return Err(format!("unsupported MCP client: {client}"));
    }
    if !matches!(scope.as_str(), "local" | "user" | "project") {
        return Err("MCP install scope must be local, user, or project".to_string());
    }
    Ok((client, scope))
}
