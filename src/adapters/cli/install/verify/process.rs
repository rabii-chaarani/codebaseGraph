mod protocol;
use super::*;
use std::io::{Error, Result};
use std::process::{Output, Stdio};
use tokio::io::BufReader;

pub(super) fn run(command: &[String], payload: &str) -> Result<Output> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            tokio::time::timeout(
                std::time::Duration::from_secs(60),
                exchange(command, payload),
            )
            .await
            .map_err(|_| Error::new(std::io::ErrorKind::TimedOut, "MCP verification timed out"))?
        })
}

async fn exchange(command: &[String], payload: &str) -> Result<Output> {
    let mut child = tokio::process::Command::new(&command[0])
        .args(&command[1..])
        .kill_on_drop(true)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let input = child
        .stdin
        .take()
        .ok_or_else(|| Error::other("missing MCP stdin"))?;
    let output = BufReader::new(
        child
            .stdout
            .take()
            .ok_or_else(|| Error::other("missing MCP stdout"))?,
    );
    let probe = protocol::exchange(input, output, payload);
    let (stdout, mut result) = tokio::try_join!(probe, child.wait_with_output())?;
    result.stdout = stdout;
    Ok(result)
}

mod directory;
pub(super) use directory::set_directory;
