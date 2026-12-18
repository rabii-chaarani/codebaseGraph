use super::*;
use std::io::{Error, Result};
use std::process::{Output, Stdio};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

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
    let mut input = child
        .stdin
        .take()
        .ok_or_else(|| Error::other("missing MCP stdin"))?;
    let mut output = BufReader::new(
        child
            .stdout
            .take()
            .ok_or_else(|| Error::other("missing MCP stdout"))?,
    );
    let mut replies = Vec::new();
    let probe = async move {
        for line in payload.lines() {
            input.write_all(format!("{line}\n").as_bytes()).await?;
            if serde_json::from_str::<serde_json::Value>(line)?
                .get("id")
                .is_some()
                && output.read_until(b'\n', &mut replies).await? == 0
            {
                return Err(Error::other("MCP server closed before answering"));
            }
        }
        drop(input);
        Ok(replies)
    };
    let (stdout, mut result) = tokio::try_join!(probe, child.wait_with_output())?;
    result.stdout = stdout;
    Ok(result)
}

pub(super) fn set_directory(process: &mut Command, repo_root: Option<&Path>) {
    #[cfg(windows)]
    if let Some(root) = repo_root {
        if process.get_current_dir().is_none() {
            process.current_dir(root);
        }
    }
    #[cfg(not(windows))]
    let _ = (process, repo_root);
}
