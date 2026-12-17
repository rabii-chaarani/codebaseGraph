use super::*;
pub(in crate::api::lifecycle) fn uninstall_server_name(
    repo_root: &Path,
    config_path: &Path,
) -> Result<String, String> {
    if config_path.exists() {
        let config = read_json_file(config_path)?;
        if let Some(name) = config
            .pointer("/mcp/server_name")
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.trim().is_empty())
        {
            return Ok(name.to_string());
        }
    }
    Ok(build_mcp_descriptor(
        None,
        Some(config_path.to_path_buf()),
        Some(repo_root.to_path_buf()),
    )?
    .name)
}
