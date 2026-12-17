use super::*;
pub(super) fn verify(spec: &McpDaemonSpec, state: &McpDaemonState) -> Result<(), String> {
    validate_daemon_identity(spec, state)?;
    if state.endpoint != spec.endpoint {
        Err("managed MCP daemon endpoint does not match requested endpoint".to_string())
    } else if state.version != env!("CARGO_PKG_VERSION") {
        Err("managed MCP daemon version does not match controller version".to_string())
    } else {
        Ok(())
    }?;
    verify_daemon_endpoint_with_root(
        &state.endpoint,
        Some(&spec.repository_fingerprint),
        Some(&spec.repo_root),
    )
    .map(|_| ())
}
