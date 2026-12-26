use super::*;
use crate::api::context::config::GraphInstallConfig;
pub(super) fn root(
    repo_root: &Path,
    config_path: Option<&Path>,
    config: Option<&GraphInstallConfig>,
) -> Option<PathBuf> {
    config.and_then(|value| {
        if matches!(
            value.schema_version,
            Some(2) | Some(INSTALL_CONFIG_SCHEMA_VERSION)
        ) {
            let configured = config_path.and_then(|config_path| {
                value
                    .storage_root
                    .as_deref()
                    .map(|path| resolve_config_path(path, config_path))
            });
            Some(configured.unwrap_or_else(|| {
                RepositoryLayout::new(&RepoPaths::derive(repo_root).state_dir)
                    .managed()
                    .storage_root()
                    .to_path_buf()
            }))
        } else {
            None
        }
    })
}
