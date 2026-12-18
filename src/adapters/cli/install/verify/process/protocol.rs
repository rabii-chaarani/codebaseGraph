use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
pub(super) async fn exchange(
    mut input: tokio::process::ChildStdin,
    mut output: BufReader<tokio::process::ChildStdout>,
    payload: &str,
) -> Result<Vec<u8>> {
    let mut replies = Vec::new();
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
    Ok(replies)
}
