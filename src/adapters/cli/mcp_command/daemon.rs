use super::*;
pub(super) fn action(args: &[String]) -> Result<&str, String> {
    let action = args.first().map(String::as_str).ok_or_else(|| {
        format!(
            "mcp daemon requires serve, start, stop, or status\n\n{}",
            mcp_help()
        )
    })?;
    if action == "serve" {
        return Err(
            "mcp daemon serve starts a blocking server; run it through the codebase-graph binary"
                .to_string(),
        );
    }
    Ok(action)
}
pub(super) fn run_mcp_daemon_command<W: Write>(
    args: &[String],
    stdout: &mut W,
) -> Result<(), String> {
    let action = action(args)?;
    let payload = service::execute(action, &args[1..])?;
    writeln!(
        stdout,
        "{}",
        serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())?
    )
    .map_err(|error| error.to_string())
}
