use super::*;
pub(crate) fn resolve_repository_root(explicit: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(path) = explicit {
        return canonical_repository_path(path);
    }
    let (config_path, config) = discover_install_config()?;
    if let Some(config) = config {
        if let Some(repo_root) = config.repo_root.as_deref() {
            return canonical_config_repository_path(repo_root, config_path.as_deref());
        }
        if let Some(config_path) = config_path {
            if let Some(root) = conventional_config_repository(&config_path) {
                return root;
            }
        }
    }
    discover_repository_root()
}
