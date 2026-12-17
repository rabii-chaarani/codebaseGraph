use super::*;
pub(super) struct Change {
    pub client: AgentHookClient,
    pub path: PathBuf,
    pub previous: Option<Vec<u8>>,
    pub rendered: Option<Value>,
    pub action: &'static str,
}
pub(super) fn remove(root: &Path, client: AgentHookClient) -> Result<Change, String> {
    let path = hook_target_path(root, client);
    if !path.exists() {
        return Ok(Change {
            client,
            path,
            previous: None,
            rendered: None,
            action: "unchanged",
        });
    }
    let previous = snapshot_file(&path)?;
    let mut value = load_json(&path)?;

    let changed = prune(&mut value);
    Ok(Change {
        client,
        path,
        previous,
        rendered: changed.then_some(value),
        action: if changed { "removed" } else { "unchanged" },
    })
}
