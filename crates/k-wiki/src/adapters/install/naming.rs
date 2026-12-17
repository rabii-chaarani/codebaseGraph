use super::*;
mod repository;
use repository::{repository_hash, sanitized_repo_name};
pub(super) fn resolve_server_name(
    requested_name: Option<&str>,
    target: &ResolvedMcpTarget,
    repository_root: &Path,
) -> Result<String, String> {
    if let Some(name) = requested_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if matches!(
            target.locality,
            McpTargetLocality::Shared | McpTargetLocality::Manual
        ) && name == DEFAULT_SERVER_NAME
        {
            return Err(format!(
                "server name `{DEFAULT_SERVER_NAME}` is reserved for repository-local registrations"
            ));
        }
        return Ok(name.to_string());
    }
    Ok(match target.locality {
        McpTargetLocality::RepositoryLocal => DEFAULT_SERVER_NAME.to_string(),
        McpTargetLocality::Shared | McpTargetLocality::Manual => shared_name(repository_root),
    })
}

pub(super) fn shared_name(repository_root: &Path) -> String {
    format!(
        "{DEFAULT_SERVER_NAME}_{}_{}",
        sanitized_repo_name(repository_root),
        repository_hash(repository_root)
    )
}
