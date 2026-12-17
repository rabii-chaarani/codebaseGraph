use super::*;
use commands::*;
use std::path::Path;
pub(super) fn install(manager: &Path, spec: &McpDaemonSpec, path: &Path) -> Result<(), String> {
    run_checked(
        manager,
        &[
            "/Create",
            "/TN",
            &spec.service_id,
            "/XML",
            &path.to_string_lossy(),
            "/F",
        ],
    )?;
    run_checked(manager, &["/Run", "/TN", &spec.service_id])
}
pub(super) fn stop(spec: &McpDaemonSpec, path: &Path, remove: bool) -> Result<(), String> {
    let schtasks = require_executable("schtasks.exe")?;
    let _ = run_output_bounded(&schtasks, &["/End", "/TN", &spec.service_id], STOP_TIMEOUT);
    if remove {
        let output = run_output_bounded(
            &schtasks,
            &["/Delete", "/TN", &spec.service_id, "/F"],
            STOP_TIMEOUT,
        )?;
        if !output.status.success() && path.exists() && !service_not_loaded(&output) {
            return Err(command_failure(&schtasks, &output));
        }
    }
    Ok(())
}
