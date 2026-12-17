use super::*;
use crate::daemon_service::{repository_fingerprint, verify_daemon_endpoint};
use serde_json::Value;
pub(in crate::adapters::cli) fn verify_mcp_install(
    descriptor: &serde_json::Value,
    client: &str,
    scope: &str,
    config_path: Option<&Path>,
) -> serde_json::Value {
    let repo_root = descriptor
        .get("repo_root")
        .and_then(serde_json::Value::as_str)
        .map(Path::new);
    let target = target_path(client, scope, repo_root, config_path);
    let (name, transport) = if descriptor["transport"] == "streamable_http" {
        ("http", http(descriptor, repo_root))
    } else {
        ("stdio", verify_stdio(descriptor))
    };
    let server_name = descriptor
        .get("name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let visibility = verify_client_visibility(
        client,
        server_name,
        repo_root,
        target.as_deref().map_err(String::as_str),
    );

    combined(name, transport, visibility)
}
pub(super) fn combined(name: &str, transport: Value, visibility: Value) -> Value {
    json!({"ok":transport["ok"].as_bool().unwrap_or(false) && visibility["ok"].as_bool().unwrap_or(true),
(name):transport,"client_visibility":visibility})
}
fn http(descriptor: &Value, repo_root: Option<&Path>) -> Value {
    let endpoint = descriptor
        .get("url")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let fingerprint = repo_root.map(repository_fingerprint);
    match verify_daemon_endpoint(endpoint, fingerprint.as_deref()) {
        Ok(payload) => payload,
        Err(error) => json!({"ok": false, "endpoint": endpoint, "error": error}),
    }
}
fn target_path(
    client: &str,
    scope: &str,
    repo_root: Option<&Path>,
    config_path: Option<&Path>,
) -> Result<std::path::PathBuf, String> {
    config_path
        .map(Path::to_path_buf)
        .map(Ok)
        .unwrap_or_else(|| {
            let root = repo_root
                .ok_or_else(|| "install response did not contain a repository root".to_string())?;
            let adapter = if client == "claude" && scope == "project" {
                "claude-project"
            } else {
                client
            };
            crate::client_config::default_client_config_path(adapter, scope, root)
        })
}
