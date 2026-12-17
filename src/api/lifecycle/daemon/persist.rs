use super::*;
pub(super) fn persist(
    config_path: &Path,
    config: &crate::api::context::GraphInstallConfig,
) -> Result<(), String> {
    let value = serde_json::to_value(config).map_err(|error| error.to_string())?;
    write_json_atomically(config_path, &value).map_err(|error| {
        format!(
            "failed to persist managed MCP daemon endpoint {}: {error}",
            config_path.display()
        )
    })?;
    Ok(())
}
