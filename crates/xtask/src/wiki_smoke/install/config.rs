use super::*;
pub(super) fn verify(
    expected_path: &Path,
    executable_text: &str,
    codex_home: &Path,
    preserved_as: &str,
) -> Result<(), String> {
    let local_config = fs::read_to_string(expected_path).map_err(|error| error.to_string())?;
    let expected_command = format!(
        "command = {}",
        serde_json::to_string(executable_text).map_err(|error| error.to_string())?
    );
    if !local_config.contains("[mcp_servers.k_wiki]")
        || !local_config
            .lines()
            .any(|line| line.trim() == expected_command)
    {
        return Err("packaged MCP install did not write the repository-local registration".into());
    }
    let shared_config =
        fs::read_to_string(codex_home.join("config.toml")).map_err(|error| error.to_string())?;
    if !shared_config.contains("model = \"preserved\"")
        || shared_config.contains("[mcp_servers.k_wiki]")
        || !shared_config.contains(&format!("[mcp_servers.{preserved_as}]"))
        || !shared_config.contains("command = \"legacy-k-wiki\"")
    {
        return Err("packaged MCP install did not preserve the shared legacy registration".into());
    }
    Ok(())
}
