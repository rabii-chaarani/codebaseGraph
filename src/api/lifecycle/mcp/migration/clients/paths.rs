use super::*;
impl Migration {
    pub(super) fn paths(
        &self,
        d: &McpServerDescriptor,
    ) -> Result<BTreeMap<PathBuf, String>, String> {
        let mut paths = BTreeMap::new();
        for adapter in target::supported_mcp_clients() {
            if target::mcp_harness_capabilities(adapter, "local").stdio {
                for scope in ["local", "user", "project"] {
                    let adapter = target::adapter_id(adapter, scope);
                    let path = crate::client_config::default_client_config_path(
                        adapter,
                        scope,
                        &d.repo_root,
                    )?;
                    paths.entry(path).or_insert(adapter.to_owned());
                }
            }
        }
        for (client, path) in &self.extra {
            let target = target::resolve_mcp_target(client, "local", d, Some(path.clone()))?;
            paths.insert(
                target
                    .path
                    .ok_or("Remote client has no stdio registration")?,
                target.client,
            );
        }
        Ok(paths)
    }
}
