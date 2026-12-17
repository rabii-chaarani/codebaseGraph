use super::*;
pub(super) fn metadata(
    setup_config: Option<&serde_json::Value>,
    repo_root: &Path,
    config_path: &Path,
    command: &str,
) -> serde_json::Value {
    let http_url = setup_config
        .and_then(|payload| payload.pointer("/mcp/http/url"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("http://127.0.0.1:{}/mcp", stable_daemon_port(repo_root)));
    let http_port =
        daemon_endpoint_port(&http_url).unwrap_or_else(|| stable_daemon_port(repo_root));
    details(http_url, http_port, config_path, command)
}
fn details(
    http_url: String,
    http_port: u16,
    config_path: &Path,
    command: &str,
) -> serde_json::Value {
    json!({
        "url": http_url,
        "start_command": [
            command,
            "mcp",
            "daemon",
            "start",
            "--config",
            config_path.to_string_lossy(),
            "--port",
            http_port.to_string()
        ],
        "host": "127.0.0.1",
        "port": http_port,
        "path": "/mcp",
        "transport_version": DAEMON_TRANSPORT_VERSION,
    })
}
