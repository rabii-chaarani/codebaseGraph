use super::*;
pub(super) fn validate_lifecycle(
    request: &RepositoryLifecycleRequest,
    expected_action: &str,
) -> Result<(), ApiError> {
    if request.action != expected_action {
        return Err(ApiError::new(
            "invalid_lifecycle_action",
            format!(
                "lifecycle request action {} does not match {expected_action}",
                request.action
            ),
        ));
    }
    validate_materialization_fields(&request.mode, expected_action)?;
    validate_agent_hooks_selection(&request.agent_hooks)?;
    if let Some(client) = request.mcp_client.as_deref() {
        clients::lifecycle(client, expected_action)?;
    }
    clients::daemon_port(request.mcp_daemon_port)
}
