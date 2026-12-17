mod deadline;
use super::*;
use std::process::{Child, Output};
pub(super) fn run(command: &str, args: &[String], timeout: u64) -> Result<Output, Value> {
    let mut child = Command::new(command)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            verification_error(&format!("configured MCP command could not start: {error}"))
        })?;
    if let Err(error) = send(&mut child).and_then(|_| deadline::wait(&mut child, timeout)) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error);
    }
    child.wait_with_output().map_err(|error| {
        verification_error(&format!("configured MCP command did not finish: {error}"))
    })
}
fn send(child: &mut Child) -> Result<(), Value> {
    if let Some(mut stdin) = child.stdin.take() {
        for payload in requests::payloads() {
            writeln!(stdin, "{payload}")
                .map_err(|_| verification_error("verification request could not be written"))?;
        }
    }
    Ok(())
}
