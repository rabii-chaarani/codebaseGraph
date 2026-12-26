use super::*;
pub(super) fn apply(
    options: &AgentHooksOptions,
    root: &std::path::Path,
    config: &std::path::Path,
    selected: &[AgentHookClient],
) -> Result<serde_json::Value, String> {
    let mut payload = reconcile_agent_hooks(root, config, selected, options.dry_run)?;
    if options.verify {
        payload["verification"] = verify_agent_hooks(root, config, selected)?;
    }
    Ok(payload)
}
