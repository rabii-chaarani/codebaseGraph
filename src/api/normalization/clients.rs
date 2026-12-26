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
