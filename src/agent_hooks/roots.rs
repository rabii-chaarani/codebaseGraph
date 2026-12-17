use super::*;
pub(super) fn validated(
    repo_root: &Path,
    setup_config: &Path,
    detailed: bool,
) -> Result<(PathBuf, PathBuf), String> {
    let setup_config = setup_config
        .canonicalize()
        .unwrap_or_else(|_| setup_config.to_path_buf());
    let config = read_install_config(&setup_config)?;
    let root = repo_root
        .canonicalize()
        .map_err(|error| format!("repository root is not readable: {error}"))?;
    let configured_root = config_root(&setup_config, &config)?;
    if root != configured_root {
        if !detailed {
            return Err("repository root does not match setup config root".to_string());
        }
        return Err(format!(
            "repository root {} does not match setup config root {}",
            root.display(),
            configured_root.display()
        ));
    }
    Ok((root, setup_config))
}
