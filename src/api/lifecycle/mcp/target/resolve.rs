use super::*;
pub fn resolve_mcp_target(
    client: &str,
    scope: &str,
    descriptor: &McpServerDescriptor,
    client_config_path: Option<PathBuf>,
) -> Result<ResolvedMcpTarget, String> {
    let (client, scope) = validate::request(client, scope)?;
    let adapter = adapter_id(&client, &scope).to_string();
    let locality = resolve_target_locality(
        &adapter,
        &scope,
        client_config_path.as_deref(),
        &descriptor.repo_root,
    )?;
    let path = location(
        &adapter,
        &scope,
        locality,
        client_config_path,
        &descriptor.repo_root,
    )?;
    Ok(ResolvedMcpTarget {
        client,
        scope,
        locality,
        path,
    })
}
fn location(
    adapter: &str,
    scope: &str,
    locality: McpTargetLocality,
    client_config_path: Option<PathBuf>,
    repo_root: &Path,
) -> Result<Option<PathBuf>, String> {
    match locality {
        McpTargetLocality::Manual => Ok(None),
        _ => match client_config_path {
            Some(path) => Ok(Some(absolutize_path(&path))),
            None => crate::client_config::default_client_config_path(adapter, scope, repo_root)
                .map(Some),
        },
    }
}
