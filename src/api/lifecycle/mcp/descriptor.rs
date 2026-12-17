use crate::api::lifecycle::config::{daemon_endpoint_port, server_command};
use crate::api::lifecycle::files::read_json_file;
use crate::api::lifecycle::mcp::target::expand_path;
use crate::api::lifecycle::mcp::types::McpServerDescriptor;
use crate::api::lifecycle::state::{safe_name, GraphStatePaths};
use crate::daemon_service::{stable_daemon_port, DAEMON_TRANSPORT_VERSION};
use serde_json::json;
use std::path::{Path, PathBuf};

pub(in crate::api::lifecycle) fn build_mcp_descriptor(
    name: Option<String>,
    config_path: Option<PathBuf>,
    repo_root: Option<PathBuf>,
) -> Result<McpServerDescriptor, String> {
    let resolved_repo_root = repo_root.unwrap_or_else(|| PathBuf::from("."));
    let config_path =
        config_path.unwrap_or_else(|| GraphStatePaths::derive(&resolved_repo_root).config_path);
    let config = config_path
        .exists()
        .then(|| read_json_file(&config_path))
        .transpose()?;
    let data = config.as_ref();
    let repo_root = location::root(data, &config_path, resolved_repo_root);
    let repo_name = location::name(data, &repo_root);
    let name =
        name.unwrap_or_else(|| format!("codebase_graph_{}", name::install_safe_name(&repo_name)));
    let (command, args) = command::resolve(data, &config_path);
    let manual_http_metadata = http::metadata(data, &repo_root, &config_path, &command);
    Ok(McpServerDescriptor {
        name,
        command,
        args,
        setup_config_path: Some(config_path),
        repo_root,
        timeout: 60,
        tool_policy: Some("graph_query_read_only".to_string()),
        manual_http_metadata: Some(manual_http_metadata),
    })
}
mod command;
mod http;
mod location;
mod name;

#[cfg(test)]
#[test]
fn commands_need_five_string_parts() {
    assert_eq!(
        command::configured(Some(&json!({"mcp":{"command":["a","b","c","d"]}}))),
        None
    );
    assert_eq!(
        command::configured(Some(&json!({"mcp":{"command":["a","b","c","d","e"]}})))
            .unwrap()
            .len(),
        5
    );
}
