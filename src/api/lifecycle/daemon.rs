mod persist;
use crate::api::context::{read_install_config, GraphInstallMcpConfig, GraphInstallMcpHttpConfig};
use crate::api::lifecycle::config::{selected_daemon_port, server_command};
use crate::api::lifecycle::state::{canonical_or_self, GraphStatePaths};
use crate::daemon_service::{
    repository_fingerprint, service_id, stable_daemon_port, DAEMON_TRANSPORT_VERSION,
};
use crate::storage::atomic::write_json_atomically;
use serde_json::json;
use std::path::Path;

pub(super) fn attach_daemon_payload(
    mut registration: serde_json::Value,
    daemon: Option<serde_json::Value>,
) -> serde_json::Value {
    if let Some(object) = registration.as_object_mut() {
        object.insert(
            "daemon".to_string(),
            daemon.unwrap_or(serde_json::Value::Null),
        );
    }
    registration
}

mod endpoint;
mod preview;
mod service;
pub(super) use endpoint::*;
pub(super) use service::*;

#[cfg(test)]
#[test]
fn initial_daemon_preview_keeps_requested_port() {
    let preview = preview::describe(Path::new("absent/.codebaseGraph/config.json"), Some(43045));
    assert_eq!(preview["endpoint"], "http://127.0.0.1:43045/mcp");
}
