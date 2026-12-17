use super::*;
pub(in crate::api::lifecycle) fn preserve_agent_hooks_config(
    config_path: &Path,
    previous: Option<&[u8]>,
) -> Result<(), String> {
    let Some(previous) = previous else {
        return Ok(());
    };
    let previous = serde_json::from_slice::<serde_json::Value>(previous).map_err(|error| {
        format!(
            "failed to decode previous setup config {} while preserving agent hooks: {error}",
            config_path.display()
        )
    })?;
    let Some(agent_hooks) = previous.get("agent_hooks") else {
        return Ok(());
    };
    let mut current = read_json_file(config_path)?;
    current["agent_hooks"] = agent_hooks.clone();
    write_json_atomically(config_path, &current).map_err(|error| {
        format!(
            "failed to preserve agent-hook ownership in {}: {error}",
            config_path.display()
        )
    })
}
