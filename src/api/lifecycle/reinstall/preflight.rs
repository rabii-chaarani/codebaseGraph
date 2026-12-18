use super::*;
pub(super) fn check(options: &LifecycleOptions, paths: &GraphStatePaths) -> Result<(), String> {
    if paths.config_path.exists() {
        crate::api::lifecycle::config::require_stdio(&paths.config_path)?;
        setup_mcp_config(options, paths, true)?;
    }
    Ok(())
}
