use super::*;
pub(super) fn register(
    options: &LifecycleOptions,
    repo_root: &Path,
    paths: &GraphStatePaths,
    previous: Option<&[u8]>,
    mut payload: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let instructions =
        upsert_instruction_block(repo_root, &options.instructions_target, &paths.config_path)?;
    let mcp_config = setup_mcp_config(options, paths, false)?;
    let agent_hooks = reconcile_agent_hooks_for_lifecycle(options, paths, false)?;
    if options.agent_hooks == "none" {
        preserve_agent_hooks_config(&paths.config_path, previous)?;
    }
    let payload_object = payload
        .as_object_mut()
        .ok_or_else(|| "reinstall activation payload must be a JSON object".to_string())?;
    payload_object.insert("instructions".to_string(), instructions);
    payload_object.insert("mcp_config".to_string(), mcp_config);
    payload_object.insert("agent_hooks".to_string(), agent_hooks);
    Ok(payload)
}
