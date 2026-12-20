use super::*;
use crate::api::json_file::read_json_file;

pub(crate) fn read_install_config(path: &Path) -> Result<GraphInstallConfig, String> {
    let value = read_json_file(path)?;
    let config: GraphInstallConfig = serde_json::from_value(value).map_err(|error| {
        format!(
            "failed to decode install config {}: {error}",
            path.display()
        )
    })?;
    validate(path, &config)?;
    Ok(config)
}
pub(super) fn validate(path: &Path, config: &GraphInstallConfig) -> Result<(), String> {
    if config.refresh.reconcile_interval_ms == 0 {
        return Err(format!(
            "install config {} refresh.reconcile_interval_ms must be positive",
            path.display()
        ));
    }
    Ok(())
}
