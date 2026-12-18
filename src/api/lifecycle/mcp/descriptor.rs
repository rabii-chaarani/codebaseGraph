use crate::api::lifecycle::config::server_command;
use crate::api::lifecycle::files::read_json_file;
use crate::api::lifecycle::mcp::target::expand_path;
use crate::api::lifecycle::mcp::types::McpServerDescriptor;
use crate::api::lifecycle::state::{safe_name, GraphStatePaths};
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
    let (command, args) = command::resolve(&config_path);
    Ok(McpServerDescriptor {
        name,
        command,
        args,
        setup_config_path: Some(config_path),
        repo_root,
        timeout: 60,
        tool_policy: Some("graph_query_read_only".to_string()),
        manual_http_metadata: None,
    })
}
mod command;
mod location;
mod name;

#[cfg(test)]
#[test]
fn repository_cannot_override_stdio_launch() {
    let root = std::env::temp_dir().join(format!("stdio-command-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("config.json");
    std::fs::write(
        &path,
        r#"{"mcp":{"command":["untrusted","a","b","c","d"]}}"#,
    )
    .unwrap();
    let descriptor = build_mcp_descriptor(None, Some(path.clone()), Some(root.clone())).unwrap();
    assert_eq!(descriptor.command, server_command());
    assert_eq!(
        descriptor.args,
        ["mcp", "start", "--config", path.to_str().unwrap()]
    );
    std::fs::remove_dir_all(root).unwrap();
}
