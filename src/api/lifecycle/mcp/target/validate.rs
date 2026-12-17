use super::*;
pub(super) fn request(client: &str, scope: &str) -> Result<(String, String), String> {
    let client = client.trim().to_ascii_lowercase();
    if client == "all" || !supported_mcp_clients().contains(&client.as_str()) {
        return Err(format!("unsupported MCP client target: {client}"));
    }
    let requested_scope = scope.trim().to_ascii_lowercase();
    if !matches!(requested_scope.as_str(), "local" | "user" | "project") {
        return Err("MCP target scope must be local, user, or project".to_string());
    }
    let scope = install_scope(&client, &requested_scope);
    Ok((client, scope))
}
