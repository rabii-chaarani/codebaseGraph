use super::*;

pub(super) fn install(
    root: &Path,
    client: AgentHookClient,
    setup_config: &Path,
    server_command: &str,
) -> Result<Change, String> {
    let path = hook_target_path(root, client);
    let previous = snapshot_file(&path)?;
    let existing = load_json(&path)?;
    let (rendered, _) = merge_hooks(client, existing.clone(), setup_config, server_command)?;
    let changed = rendered != existing;
    let action = if !changed {
        "unchanged"
    } else if previous.is_some() {
        "updated"
    } else {
        "created"
    };

    Ok(Change {
        client,
        path,
        previous,
        rendered: changed.then_some(rendered),
        action,
    })
}
