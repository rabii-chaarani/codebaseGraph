use super::*;
pub(super) fn serve_mcp(bundle: &Path) -> Result<(), TransportError> {
    let api = api_for_mcp_bundle(bundle)?;
    let mut session = mcp::McpSession::default();
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();

    for line in stdin.lock().lines() {
        let line = line
            .map_err(|_| TransportError::new("invalid_request", "MCP input could not be read"))?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = respond(&line, &mut session, &api) {
            writeln!(stdout, "{response}")
                .and_then(|_| stdout.flush())
                .map_err(|_| {
                    TransportError::new("invalid_request", "MCP response could not be written")
                })?;
        }
    }
    Ok(())
}
