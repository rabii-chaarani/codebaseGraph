use super::*;
pub(in crate::api::lifecycle) fn setup_mcp_config(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    let descriptor = server::descriptor(paths)?;
    if options.skip_mcp_config || options.mcp_client == "none" {
        return Ok(skipped::payload(options, &descriptor));
    }
    register::install(options, dry_run, descriptor)
}
