use super::*;
pub(super) fn lifecycle(client: &str, expected_action: &str) -> Result<(), ApiError> {
    let special_allowed = match expected_action {
        "uninstall" => client == "all",
        _ => client == "none",
    };
    if !special_allowed && !supported_mcp_clients().contains(&client) {
        return Err(ApiError::new(
            "invalid_mcp_client",
            format!("unsupported MCP client: {client}"),
        ));
    }
    Ok(())
}
pub(super) fn daemon_port(port: Option<u16>) -> Result<(), ApiError> {
    if port == Some(0) {
        return Err(ApiError::new(
            "invalid_mcp_daemon_port",
            "MCP daemon port must be between 1 and 65535",
        ));
    }
    Ok(())
}
