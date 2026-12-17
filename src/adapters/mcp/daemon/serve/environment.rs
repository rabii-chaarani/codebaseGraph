use super::*;
use std::fs;
pub(super) fn acquire(spec: &McpDaemonSpec) -> Result<fs::File, String> {
    fs::create_dir_all(&spec.state_dir).map_err(|error| {
        format!(
            "failed to create daemon state directory {}: {error}",
            spec.state_dir.display()
        )
    })?;
    process::become_process_group_owner()
        .map_err(|error| record_daemon_failure_message(spec, "process_group", error))?;
    let lock = open_private_file(&spec.lock_path())
        .map_err(|error| record_daemon_failure_message(spec, "lock_open", error))?;
    lock.try_lock_exclusive().map_err(|error| {
        record_daemon_failure_message(
            spec,
            "lock_acquire",
            format!(
                "MCP daemon is already running for repository {}: {error}",
                spec.repo_root.display()
            ),
        )
    })?;
    Ok(lock)
}
