use crate::support::smoke_command;
use serde_json::json;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
mod schema;
pub(super) fn run(executable: &Path, bundle: &Path, current_dir: &Path) -> Result<(), String> {
    let mut child = smoke_command(executable, current_dir)?
        .arg("mcp")
        .arg(bundle)
        .current_dir(current_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to spawn wiki MCP server: {error}"))?;
    send(&mut child)?;
    let output = child
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    schema::check(output)
}
fn send(child: &mut std::process::Child) -> Result<(), String> {
    let mut stdin = child.stdin.take().ok_or("missing wiki MCP stdin")?;
    writeln!(
        stdin,
        "{}",
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {"protocolVersion": "2025-11-25"}
        })
    )
    .map_err(|error| error.to_string())?;
    writeln!(
        stdin,
        "{}",
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
    )
    .map_err(|error| error.to_string())
}
