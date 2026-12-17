use super::*;
pub(super) fn validate(
    selector: &RepoSelector,
    config: Option<&GraphInstallConfig>,
    config_path: Option<&Path>,
    root: &Path,
    config_root: &Path,
) -> Result<(), String> {
    let direct_override = selector.db_path.is_some() || selector.manifest_path.is_some();
    let managed_config =
        config.is_some_and(|value| value.schema_version.is_some() || value.storage_root.is_some());
    if (!direct_override || managed_config) && config_root != root {
        return Err(format!(
            "repository root {} conflicts with install config root {} in {}",
            root.display(),
            config_root.display(),
            config_path
                .map(Path::display)
                .map(|value| value.to_string())
                .unwrap_or_else(|| "selected install config".to_string())
        ));
    }
    Ok(())
}
