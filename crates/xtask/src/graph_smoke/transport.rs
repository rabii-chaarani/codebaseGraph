use super::validate_mcp_smoke_output;
use crate::support::smoke_command;
use serde_json::json;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
pub(super) fn smoke_mcp_stdio(
    executable: &Path,
    repo_root: &Path,
    fixture: &Path,
) -> Result<(), String> {
    let mut child = smoke_command(executable, fixture)?
        .args(["mcp", "start", "--repo-root"])
        .arg(repo_root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to spawn MCP server: {error}"))?;
    let write_result = send(&mut child);
    if let Err(error) = write_result {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("failed to write MCP smoke requests: {error}"));
    }

    let output = child
        .wait_with_output()
        .map_err(|error| format!("failed to collect MCP smoke output: {error}"))?;
    validate_mcp_smoke_output(&output)
}
fn send(child: &mut std::process::Child) -> std::io::Result<()> {
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::BrokenPipe, "missing MCP stdin"))?;
    let initialize = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "xtask-smoke", "version": "0"}
        }
    });
    writeln!(stdin, "{initialize}")?;
    let initialized = json!({"jsonrpc":"2.0","method":"notifications/initialized","params":{}});
    writeln!(stdin, "{initialized}")?;
    let tools = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}});
    writeln!(stdin, "{tools}")?;
    Ok::<(), std::io::Error>(())
}
