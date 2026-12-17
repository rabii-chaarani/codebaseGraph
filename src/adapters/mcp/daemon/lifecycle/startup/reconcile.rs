use super::*;
pub(in crate::adapters::mcp::daemon) fn reconciliation_reasons(
    spec: &McpDaemonSpec,
    state: Option<&McpDaemonState>,
    healthy: bool,
    service: &PlatformServiceStatus,
) -> Result<Vec<&'static str>, String> {
    let mut reasons = Vec::new();
    if let Some(state) = state {
        validate_daemon_identity(spec, state)?;
        if state.endpoint != spec.endpoint {
            reasons.push("endpoint_mismatch");
        }
        if state.version != env!("CARGO_PKG_VERSION") {
            reasons.push("runtime_version_mismatch");
        }
    }
    if !service.manifest_current {
        reasons.push("manifest_drift");
    }
    if service.loaded == Some(false) {
        reasons.push("service_not_loaded");
    }
    if !healthy && reasons.is_empty() {
        reasons.push("not_running");
    }
    reasons.sort_unstable();
    reasons.dedup();
    Ok(reasons)
}
