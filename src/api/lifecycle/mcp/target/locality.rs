use super::*;
pub(super) fn resolve_target_locality(
    adapter: &str,
    scope: &str,
    explicit_path: Option<&Path>,
    repo_root: &Path,
) -> Result<McpTargetLocality, String> {
    if manual_metadata_client(adapter) {
        return Ok(McpTargetLocality::Manual);
    }
    if let Some(path) = explicit_path {
        let repo_root = repo_root.canonicalize().map_err(|error| {
            format!(
                "failed to resolve repository root {}: {error}",
                repo_root.display()
            )
        })?;
        let absolute = normalize_existing_or_absolute_path(&absolutize_path(path));
        return Ok(if absolute.starts_with(&repo_root) {
            McpTargetLocality::RepositoryLocal
        } else {
            McpTargetLocality::Shared
        });
    }
    Ok(default_for(adapter, scope))
}
pub(super) fn default_for(adapter: &str, scope: &str) -> McpTargetLocality {
    match (adapter, scope) {
        ("codex", "user") => McpTargetLocality::Shared,
        ("codex" | "claude-project" | "github-copilot", _) | ("generic" | "claude", "project") => {
            McpTargetLocality::RepositoryLocal
        }
        _ => McpTargetLocality::Shared,
    }
}
