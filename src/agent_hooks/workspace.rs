use super::*;
pub(super) fn config_root(
    config_path: &Path,
    config: &GraphInstallConfig,
) -> Result<PathBuf, String> {
    let root = config
        .repo_root
        .clone()
        .or_else(|| {
            config_path
                .parent()
                .and_then(Path::parent)
                .map(Path::to_path_buf)
        })
        .ok_or_else(|| "setup config does not identify a repository root".to_string())?;
    root.canonicalize()
        .map_err(|error| format!("repository root is not readable: {error}"))
}

pub(super) fn validate_cwd(input: &Value, root: &Path) -> Result<(), String> {
    let cwd = get_string(
        input,
        &[
            "cwd",
            "working_directory",
            "workspaceRoot",
            "workspace_root",
        ],
    )
    .map(PathBuf::from)
    .unwrap_or_else(|| root.to_path_buf());
    let cwd = cwd
        .canonicalize()
        .map_err(|error| format!("hook working directory is not readable: {error}"))?;
    if !cwd.starts_with(root) {
        return Err(format!(
            "hook working directory {} does not belong to repository {}",
            cwd.display(),
            root.display()
        ));
    }

    Ok(())
}
