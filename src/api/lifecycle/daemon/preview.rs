use super::*;
pub(super) fn describe(config_path: &Path, port: Option<u16>) -> serde_json::Value {
    let spec = match crate::daemon_service::McpDaemonSpec::from_config(config_path, port) {
        Ok(spec) => spec,
        // A first-install dry run intentionally has no config file yet.
        // Still report the daemon that would be provisioned instead of
        // turning preview into a failing read of future state.
        Err(_) => return initial(config_path, port),
    };
    json!({
        "action": "dry_run",
        "endpoint": spec.endpoint,
        "service_id": spec.service_id,
        "repository_fingerprint": spec.repository_fingerprint,
    })
}
fn initial(config_path: &Path, port: Option<u16>) -> serde_json::Value {
    let repo_root = config_path
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new("."));
    let repo_root = canonical_or_self(repo_root);
    let port = port.unwrap_or_else(|| stable_daemon_port(&repo_root));
    let fingerprint = repository_fingerprint(&repo_root);
    json!({
        "action": "dry_run",
        "endpoint": format!("http://127.0.0.1:{port}/mcp"),
        "service_id": service_id(&fingerprint),
        "repository_fingerprint": fingerprint,
    })
}
