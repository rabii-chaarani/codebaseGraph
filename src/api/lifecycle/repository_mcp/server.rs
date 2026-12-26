use super::*;
pub(super) fn descriptor(paths: &GraphStatePaths) -> Result<McpServerDescriptor, String> {
    let repo_root = paths
        .state_dir
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    build_mcp_descriptor(
        Some("codebase_graph".to_string()),
        Some(paths.config_path.clone()),
        Some(repo_root),
    )
}
