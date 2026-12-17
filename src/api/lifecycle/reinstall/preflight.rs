use super::*;
pub(super) fn check(options: &LifecycleOptions, paths: &GraphStatePaths) -> Result<(), String> {
    if paths.config_path.exists() {
        setup_mcp_config(options, paths, true)?;
    }
    if !options.dry_run && paths.config_path.exists() {
        stop_managed_daemon(&paths.config_path, true, false)?;
    }
    Ok(())
}
