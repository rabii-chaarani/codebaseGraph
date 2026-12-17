use super::*;
pub(super) fn discover_install_config(
) -> Result<(Option<PathBuf>, Option<GraphInstallConfig>), String> {
    let current_dir = std::env::current_dir()
        .map_err(|error| format!("failed to read current directory: {error}"))?;
    for ancestor in current_dir.ancestors() {
        let config_path = ancestor.join(".codebaseGraph").join("config.json");
        if config_path.exists() {
            let config_path = canonical_config_path(&config_path)?;
            return Ok((
                Some(config_path.clone()),
                Some(read_install_config(&config_path)?),
            ));
        }
    }
    Ok((None, None))
}

pub(super) fn discover_repository_root() -> Result<PathBuf, String> {
    let current_dir = std::env::current_dir()
        .map_err(|error| format!("failed to read current directory: {error}"))?;
    if let Some(git_root) = current_dir
        .ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
    {
        return canonical_repository_path(git_root);
    }
    canonical_repository_path(&current_dir)
}
