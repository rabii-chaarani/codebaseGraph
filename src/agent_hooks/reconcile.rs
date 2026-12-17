use super::*;
pub(crate) fn reconcile_agent_hooks(
    repo_root: &Path,
    setup_config: &Path,
    clients: &[AgentHookClient],
    dry_run: bool,
) -> Result<Value, String> {
    let server_command = std::env::current_exe()
        .map_err(|error| format!("failed to resolve codebase-graph executable: {error}"))?;
    reconcile_agent_hooks_with_command(
        repo_root,
        setup_config,
        &server_command.to_string_lossy(),
        clients,
        dry_run,
    )
}

pub(crate) fn reconcile_agent_hooks_with_command(
    repo_root: &Path,
    setup_config: &Path,
    server_command: &str,
    clients: &[AgentHookClient],
    dry_run: bool,
) -> Result<Value, String> {
    let (root, setup_config) = roots::validated(repo_root, setup_config, true)?;
    let previous = snapshot_file(&setup_config)?;
    let plan = clients
        .iter()
        .map(|&client| planning::install(&root, client, &setup_config, server_command))
        .collect::<Result<Vec<_>, _>>()?;
    if !dry_run {
        transaction::apply(&plan, &setup_config, previous.as_deref(), clients, true)?;
    }
    Ok(summary::report(plan, dry_run, true))
}
