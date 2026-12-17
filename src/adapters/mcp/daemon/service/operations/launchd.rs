use super::*;
use commands::*;
use std::path::Path;
pub(super) fn install(manager: &Path, spec: &McpDaemonSpec, path: &Path) -> Result<(), String> {
    let domain = format!("gui/{}", effective_user_id());
    let _ = run_output_bounded(
        manager,
        &["bootout", &format!("{domain}/{}", spec.service_id)],
        STOP_TIMEOUT,
    );
    run_checked(manager, &["bootstrap", &domain, &path.to_string_lossy()])?;
    run_checked(
        manager,
        &["kickstart", "-k", &format!("{domain}/{}", spec.service_id)],
    )
}
pub(super) fn stop(spec: &McpDaemonSpec, path: &Path) -> Result<(), String> {
    let launchctl = require_executable("launchctl")?;
    let target = format!("gui/{}/{}", effective_user_id(), spec.service_id);
    let output = run_output_bounded(&launchctl, &["bootout", &target], STOP_TIMEOUT)?;
    if !output.status.success() && path.exists() && !service_not_loaded(&output) {
        return Err(command_failure(&launchctl, &output));
    }
    Ok(())
}
