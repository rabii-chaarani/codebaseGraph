use super::*;
pub(in crate::api::lifecycle) fn write_setup_config(
    paths: &GraphStatePaths,
    repo_root: &Path,
) -> Result<&'static str, String> {
    let mut payload = setup_config_payload(paths, repo_root);
    let mut action = "created";
    if paths.config_path.exists() {
        let previous = read_json_file(&paths.config_path)?;
        preserve(&mut payload, &previous);
        // Keep the prior ownership record long enough for lifecycle
        // reconciliation to remove deselected managed handlers. The
        // reconciler then writes the desired replacement set atomically.
        if let Some(agent_hooks) = previous.get("agent_hooks") {
            payload["agent_hooks"] = agent_hooks.clone();
        }
        if previous == payload {
            return Ok("unchanged");
        }
        action = "updated";
    }
    write(paths, &payload)?;
    Ok(action)
}
fn write(paths: &GraphStatePaths, payload: &serde_json::Value) -> Result<(), String> {
    if let Some(parent) = paths.config_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create config directory {}: {error}",
                parent.display()
            )
        })?;
    }
    write_json_atomically(&paths.config_path, payload).map_err(|error| {
        format!(
            "failed to write install config {} atomically: {error}",
            paths.config_path.display()
        )
    })?;
    Ok(())
}

fn preserve(payload: &mut serde_json::Value, previous: &serde_json::Value) {
    if crate::api::syntax_v6() {
        for key in [
            "storage_root",
            "database_path",
            "manifest_path",
            "materialization",
            "refresh",
            "query_execution",
        ] {
            if let Some(value) = previous.get(key) {
                payload[key] = value.clone();
            }
        }
    }
}
