use super::*;
pub(super) fn resolve(
    explicit_config: Option<PathBuf>,
    explicit_root: Option<&Path>,
) -> Result<(Option<PathBuf>, Option<GraphInstallConfig>), String> {
    Ok(if let Some(path) = explicit_config {
        (Some(path.clone()), Some(read_install_config(&path)?))
    } else if let Some(root) = explicit_root {
        let path = root.join(".codebaseGraph").join("config.json");
        if path.exists() {
            let path = canonical_config_path(&path)?;
            (Some(path.clone()), Some(read_install_config(&path)?))
        } else {
            (None, None)
        }
    } else {
        discover_install_config()?
    })
}
