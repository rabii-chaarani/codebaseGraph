use serde_json::json;
pub(super) use server::endpoint_port;

mod control;
mod health;
mod repository;
pub(super) mod schemas;
mod server;
mod session;
mod transport;
pub(super) use control::*;

pub(crate) fn verify_daemon_endpoint(
    endpoint: &str,
    expected_fingerprint: Option<&str>,
) -> Result<serde_json::Value, String> {
    verify_daemon_endpoint_with_root(endpoint, expected_fingerprint, None)
}

pub(super) fn verify_daemon_endpoint_with_root(
    endpoint: &str,
    expected_fingerprint: Option<&str>,
    expected_repo_root: Option<&std::path::Path>,
) -> Result<serde_json::Value, String> {
    let (port, health) = server::verified(endpoint, expected_fingerprint)?;
    let (initialized, tool_count) = session::handshake(port)?;
    let graph_health = health::graph_health(endpoint, expected_fingerprint, expected_repo_root)?;
    if let Some(root) = expected_repo_root {
        repository::verify(&graph_health, root)?;
    }
    Ok(json!({
        "ok": true,
        "health": health,
        "initialize": initialized,
        "graph_health": graph_health,
        "tool_count": tool_count,
        "checks": {
            "server_identity": true,
            "repository_fingerprint": expected_fingerprint.is_none_or(|expected| health["repository_fingerprint"] == expected),
            "initialize": true,
            "tool_schemas": true,
            "repository_root": true,
        }
    }))
}
