use super::*;
pub(super) fn apply(
    action: &str,
    options: &AgentHooksOptions,
) -> Result<serde_json::Value, String> {
    if options.managed_id != MANAGED_ID {
        return Err(format!("--managed-id must be {MANAGED_ID}"));
    }
    let (root, config) = options.paths()?;
    let selected = resolve_agent_hook_clients(&options.client, &options.client)?;
    match action {
        "install" => install::apply(options, &root, &config, &selected),
        "remove" => remove_agent_hooks(&root, &config, &selected, options.dry_run),
        "verify" => verify_agent_hooks(&root, &config, &selected),
        _ => unreachable!(),
    }
}
