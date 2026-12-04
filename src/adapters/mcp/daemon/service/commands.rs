use crate::adapters::mcp::daemon::state::{truncate_utf8, MAX_FAILURE_MESSAGE_BYTES};
use crate::adapters::mcp::daemon::START_TIMEOUT;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

pub(super) fn run_checked(program: &Path, args: &[&str]) -> Result<(), String> {
    let output = run_output_bounded(program, args, START_TIMEOUT)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(command_failure(program, &output))
    }
}

pub(super) fn run_output_bounded(
    program: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<std::process::Output, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to run {}: {error}", program.display()))?;
    let deadline = Instant::now() + timeout;
    loop {
        match child
            .try_wait()
            .map_err(|error| format!("failed to wait for {}: {error}", program.display()))?
        {
            Some(_) => {
                return child.wait_with_output().map_err(|error| {
                    format!("failed to collect {} output: {error}", program.display())
                })
            }
            None if Instant::now() < deadline => thread::sleep(Duration::from_millis(25)),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "{} did not finish within {} seconds",
                    program.display(),
                    timeout.as_secs()
                ));
            }
        }
    }
}

pub(super) fn command_failure(program: &Path, output: &std::process::Output) -> String {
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

pub(super) fn require_executable(name: &str) -> Result<PathBuf, String> {
    executable_in_path(name).ok_or_else(|| {
        format!(
            "platform service manager executable {name} is unavailable; refusing to fall back to stdio"
        )
    })
}

pub(super) fn executable_in_path(name: &str) -> Option<PathBuf> {
    let candidate = Path::new(name);
    if candidate.components().count() > 1 && candidate.is_file() {
        return Some(candidate.to_path_buf());
    }
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths)
            .map(|directory| directory.join(name))
            .find(|path| path.is_file())
    })
}
