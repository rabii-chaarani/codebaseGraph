use super::*;
use std::collections::BTreeMap;
impl Migration {
    pub(super) fn clients(
        &self,
        d: &McpServerDescriptor,
        url: &str,
    ) -> Result<Vec<Change>, String> {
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
        let mut edits = Vec::new();
        for (path, adapter) in paths {
            if let Some(change) = prepare(path, &adapter, d, url)? {
                edits.push(change)
            }
        }
        Ok(edits)
    }
}
fn prepare(
    path: PathBuf,
    adapter: &str,
    d: &McpServerDescriptor,
    url: &str,
) -> Result<Option<Change>, String> {
    if !path.try_exists().map_err(error)? {
        return Ok(None);
    }
    let before = config::read(&path)?;
    if !before.contains(url) {
        return Ok(None);
    }
    let after =
        convert(adapter, &before, d, url).map_err(|e| format!("{}: {e}", path.display()))?;
    if after.as_deref().unwrap_or(&before).contains(url) {
        return Err(format!(
            "Unrecognized server name at {}. Inspect this registration before migrating.",
            path.display()
        ));
    }
    Ok(after.map(|after| Change {
        path,
        before,
        after,
    }))
}

fn convert(
    adapter: &str,
    text: &str,
    d: &McpServerDescriptor,
    url: &str,
) -> Result<Option<String>, String> {
    let mut legacy = d.clone();
    legacy.name = "codebase_graph".into();
    let first = formats::migrate(adapter, text, d, url)?;
    let second = formats::migrate(adapter, first.as_deref().unwrap_or(text), &legacy, url)?;
    Ok(second.or(first))
}
