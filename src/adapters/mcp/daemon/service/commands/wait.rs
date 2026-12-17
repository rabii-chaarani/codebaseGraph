use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};
pub(in crate::adapters::mcp::daemon::service) fn run_output_bounded(
    program: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<std::process::Output, String> {
    let child = Command::new(program)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to run {}: {error}", program.display()))?;
    wait(child, program, timeout)
}
fn wait(
    mut child: std::process::Child,
    program: &Path,
    timeout: Duration,
) -> Result<std::process::Output, String> {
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
