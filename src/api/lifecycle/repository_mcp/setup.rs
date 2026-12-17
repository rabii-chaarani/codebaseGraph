use super::*;
pub(in crate::api::lifecycle) fn setup_mcp_config(
    options: &LifecycleOptions,
    paths: &GraphStatePaths,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    let descriptor = server::descriptor(paths)?;
    let hooks_require_daemon =
        !crate::agent_hooks::resolve_agent_hook_clients(&options.agent_hooks, &options.mcp_client)?
            .is_empty();
    if options.skip_mcp_config || options.mcp_client == "none" {
        let service = daemon::ensure(options, paths, dry_run, hooks_require_daemon)?;
        return Ok(skipped::payload(options, &descriptor, service));
    }
    register::install(options, paths, dry_run, hooks_require_daemon, descriptor)
}
