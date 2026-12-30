use super::*;
pub(super) fn resolve_runtime_with_rebuild(
    selector: &RepoSelector,
    explicit_rebuild: bool,
) -> Result<RepoRuntime, String> {
    let selector = bind_repo_selector(selector)?;
    let repo_root = selector
        .repo_root
        .clone()
        .ok_or_else(|| "repository selector did not resolve a repository root".to_string())?;
    let paths = RepoPaths::derive(&repo_root);
    check_root(&repo_root)?;
    let config_path = selector
        .config_path
        .clone()
        .unwrap_or_else(|| paths.config_path.clone());
    let config = if config_path.exists() {
        Some(read_install_config(&config_path)?)
    } else {
        None
    };

    select::dispatch(
        repo_root,
        paths,
        config_path,
        config.as_ref(),
        &selector,
        explicit_rebuild,
    )
}

fn check_root(root: &Path) -> Result<(), String> {
    if crate::api::syntax_v6() {
        crate::api::syntax::store(root).map_err(|e| e.message)?;
    }
    Ok(())
}
