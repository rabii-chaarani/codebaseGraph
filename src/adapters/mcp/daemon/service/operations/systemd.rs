use super::*;
use commands::*;
use std::path::Path;
pub(super) fn install(manager: &Path, spec: &McpDaemonSpec) -> Result<(), String> {
    run_checked(manager, &["--user", "daemon-reload"])?;
    run_checked(
        manager,
        &[
            "--user",
            "enable",
            "--now",
            &format!("{}.service", spec.service_id),
        ],
    )
}
pub(super) fn stop(spec: &McpDaemonSpec, path: &Path, remove: bool) -> Result<(), String> {
    let systemctl = require_executable("systemctl")?;
    let unit = format!("{}.service", spec.service_id);
    let output = run_output_bounded(&systemctl, &["--user", "stop", &unit], STOP_TIMEOUT)?;
    if !output.status.success() && path.exists() {
        return Err(command_failure(&systemctl, &output));
    }
    if remove {
        let _ = run_output_bounded(&systemctl, &["--user", "disable", &unit], STOP_TIMEOUT);
        let _ = run_output_bounded(&systemctl, &["--user", "daemon-reload"], STOP_TIMEOUT);
    }
    Ok(())
}
