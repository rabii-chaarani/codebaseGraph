use super::*;
pub(super) fn root(
    selector: &RepoSelector,
    explicit_root: Option<PathBuf>,
    config_root: Option<PathBuf>,
    config_path: Option<&Path>,
    config: Option<&GraphInstallConfig>,
) -> Result<PathBuf, String> {
    if let Some(root) = explicit_root {
        if let Some(expected) = config_root {
            conflict::validate(selector, config, config_path, &root, &expected)?;
        }
        return Ok(root);
    }
    if let Some(root) = config_root {
        return Ok(root);
    }
    if let Some(result) = config_path.and_then(conventional_config_repository) {
        return result;
    }
    discover_repository_root()
}
