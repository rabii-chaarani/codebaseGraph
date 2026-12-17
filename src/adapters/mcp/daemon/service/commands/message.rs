use crate::adapters::mcp::daemon::state::{truncate_utf8, MAX_FAILURE_MESSAGE_BYTES};
use std::path::Path;
pub(in crate::adapters::mcp::daemon::service) fn command_failure(
    program: &Path,
    output: &std::process::Output,
) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let detail = if stderr.trim().is_empty() {
        stdout.trim()
    } else {
        stderr.trim()
    };
    format!(
        "{} failed with status {}: {}",
        program.display(),
        output.status,
        truncate_utf8(detail, MAX_FAILURE_MESSAGE_BYTES)
    )
}

pub(in crate::adapters::mcp::daemon) fn service_not_loaded(output: &std::process::Output) -> bool {
    let stderr = String::from_utf8_lossy(&output.stderr).to_ascii_lowercase();
    stderr.contains("could not find service")
        || stderr.contains("could not be found")
        || stderr.contains("not found")
        || stderr.contains("no such process")
        || stderr.contains("cannot find the file")
        || stderr.contains("the system cannot find")
        || stderr.contains("does not exist")
}
