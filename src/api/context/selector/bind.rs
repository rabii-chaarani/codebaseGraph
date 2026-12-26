use super::*;
/// Resolve one repository selector into the canonical repository identity used by
/// storage, coordination, source scanning, and configuration lookup.
///
/// This function deliberately only reads configuration and canonicalizes paths;
/// it does not open a graph database or acquire a lease. Callers that need a
/// runtime can safely use the returned selector as the single pinned identity.
pub(crate) fn bind_repo_selector(selector: &RepoSelector) -> Result<RepoSelector, String> {
    let explicit_root = selector
        .repo_root
        .as_deref()
        .map(canonical_repository_path)
        .transpose()?;
    let explicit_config = selector
        .config_path
        .as_deref()
        .map(canonical_config_path)
        .transpose()?;

    let (config_path, config) = install::resolve(explicit_config, explicit_root.as_deref())?;
    let config_root = config
        .as_ref()
        .and_then(|value| value.repo_root.as_deref())
        .map(|path| canonical_config_repository_path(path, config_path.as_deref()))
        .transpose()?;

    let repo_root = choose::root(
        selector,
        explicit_root,
        config_root,
        config_path.as_deref(),
        config.as_ref(),
    )?;
    finish(selector, repo_root, config_path)
}
fn finish(
    selector: &RepoSelector,
    repo_root: PathBuf,
    config_path: Option<PathBuf>,
) -> Result<RepoSelector, String> {
    Ok(RepoSelector {
        repo_root: Some(repo_root),
        config_path,
        db_path: selector
            .db_path
            .as_deref()
            .map(resolve_selector_path)
            .transpose()?,
        manifest_path: selector
            .manifest_path
            .as_deref()
            .map(resolve_selector_path)
            .transpose()?,
    })
}
