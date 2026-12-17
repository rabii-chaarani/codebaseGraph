use super::*;
pub(crate) fn remove_agent_hooks(
    repo_root: &Path,
    setup_config: &Path,
    clients: &[AgentHookClient],
    dry_run: bool,
) -> Result<Value, String> {
    let (root, setup_config) = roots::validated(repo_root, setup_config, false)?;
    let config_snapshot = snapshot_file(&setup_config)?;

    let plan = clients
        .iter()
        .map(|&client| change::remove(&root, client))
        .collect::<Result<Vec<_>, _>>()?;
    if !dry_run {
        transaction::apply(
            &plan,
            &setup_config,
            config_snapshot.as_deref(),
            clients,
            false,
        )?;
    }
    Ok(summary::report(plan, dry_run, false))
}
