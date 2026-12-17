use super::*;
pub(super) fn capture(
    scope: &str,
    descriptor: &McpServerDescriptor,
) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>, String> {
    let clients = supported_mcp_clients();
    let mut snapshots = BTreeMap::<PathBuf, Option<Vec<u8>>>::new();
    for candidate in clients {
        let target = resolve_mcp_target(candidate, scope, descriptor, None)?;
        if let Some(path) = target.path {
            snapshots
                .entry(path.clone())
                .or_insert(snapshot_file(&path)?);
        }
    }
    Ok(snapshots)
}
