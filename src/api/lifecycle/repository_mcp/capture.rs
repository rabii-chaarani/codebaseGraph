use super::*;
pub(super) fn capture(
    client: &str,
    scope: &str,
    descriptor: &McpServerDescriptor,
    path: Option<&Path>,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    let scope = selection::scope(client, scope);
    let clients = selection::clients(client);
    let mut snapshots = BTreeMap::new();
    for client in clients {
        let target = resolve_mcp_target(client, scope, descriptor, path.map(Path::to_path_buf))?;
        if let Some(path) = target.path {
            snapshots.insert(path.clone(), snapshot_file(&path)?);
        }
    }
    Ok(snapshots)
}
