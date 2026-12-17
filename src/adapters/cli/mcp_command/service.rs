use super::*;
pub(super) fn execute(action: &str, args: &[String]) -> Result<serde_json::Value, String> {
    let options = McpDaemonOptions::parse(args)?;
    match action {
        "start" => start_mcp_daemon(&options),
        "stop" => stop_mcp_daemon(&options, false),
        "status" => status_mcp_daemon(&options),
        other => Err(format!(
            "unknown mcp daemon command: {other}\n\n{}",
            mcp_help()
        )),
    }
}
