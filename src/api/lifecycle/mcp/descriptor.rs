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
    let config_path = config_path
        .clone()
        .unwrap_or_else(|| GraphStatePaths::derive(&resolved_repo_root).config_path);
    let setup_config = if config_path.exists() {
        Some(read_json_file(&config_path)?)
    } else {
        None
    };
    let repo_root = setup_config
        .as_ref()
        .and_then(|payload| payload.get("repo_root"))
        .and_then(serde_json::Value::as_str)
        .map(expand_path)
        .unwrap_or_else(|| {
            config_path
                .parent()
                .and_then(Path::parent)
                .map(Path::to_path_buf)
                .unwrap_or(resolved_repo_root.clone())
        });
    let repo_name = setup_config
        .as_ref()
        .and_then(|payload| payload.get("repo_name"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| {
            safe_name(
                repo_root
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("repository"),
            )
        });
    let name = name.unwrap_or_else(|| format!("codebase_graph_{}", install_safe_name(&repo_name)));
    let command_from_config = setup_config
        .as_ref()
        .and_then(|payload| payload.pointer("/mcp/command"))
        .and_then(serde_json::Value::as_array)
        .and_then(|values| {
            let command: Option<Vec<String>> = values
                .iter()
                .map(|value| value.as_str().map(str::to_string))
                .collect();
            command.filter(|parts| parts.len() >= 5)
        });
    let (command, args) = if let Some(mut parts) = command_from_config {
        let command = parts.remove(0);
        (command, parts)
    } else {
        (
            server_command(),
            vec![
                "mcp".to_string(),
                "start".to_string(),
                "--config".to_string(),
                config_path.to_string_lossy().to_string(),
            ],
        )
    };
    let http_url = setup_config
        .as_ref()
        .and_then(|payload| payload.pointer("/mcp/http/url"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("http://127.0.0.1:{}/mcp", stable_daemon_port(&repo_root)));
    let http_port =
        daemon_endpoint_port(&http_url).unwrap_or_else(|| stable_daemon_port(&repo_root));
    let manual_http_metadata = json!({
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
    });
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

fn install_safe_name(value: &str) -> String {
    let normalized: String = value
        .trim()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    normalized.trim_matches(['.', '_', '-']).to_string()
}
