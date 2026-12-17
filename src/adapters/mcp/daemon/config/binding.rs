use super::*;
use crate::api::{context::bind_repo_selector, RepoSelector};
impl McpDaemonSpec {
    pub(crate) fn from_options(options: &McpDaemonOptions) -> Result<Self, String> {
        let config_path = options.config_path()?;
        let spec = Self::from_config(&config_path, options.port)?;
        if let Some(explicit_root) = options.repo_root.as_deref() {
            let bound = bind_repo_selector(&RepoSelector {
                repo_root: Some(explicit_root.to_path_buf()),
                config_path: Some(config_path.clone()),
                db_path: None,
                manifest_path: None,
            })?;
            if bound.repo_root.as_deref() != Some(spec.repo_root.as_path()) {
                return Err(format!(
                    "daemon repository root {} conflicts with config-selected root {}",
                    bound
                        .repo_root
                        .as_deref()
                        .map(Path::display)
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "unknown".to_string()),
                    spec.repo_root.display()
                ));
            }
        }
        Ok(spec)
    }
}
