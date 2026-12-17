use super::{
    options::McpServeOptions,
    protocol::{handle_mcp_message, parse_mcp_payload, rpc_error, McpSession},
    refresh::start_configured_api,
};
use serde_json::json;
use std::io::{BufRead, Write};
mod frame;
mod payload;
pub(crate) fn serve_mcp_stdio<R: BufRead, W: Write>(
    options: &McpServeOptions,
    mut input: R,
    output: &mut W,
) -> Result<(), String> {
    let mut options = options.clone();
    options.api = Some(start_configured_api(&options)?);
    let mut session = McpSession::default();
    while let Some(message) = read_mcp_message(&mut input, output)? {
        if let Some(response) = handle_mcp_message(message, &mut session, &options) {
            write_mcp_message(output, &response)?;
        }
    }
    Ok(())
}

mod reader;
pub(in crate::adapters) use reader::read_mcp_message;
pub(in crate::adapters) fn log_mcp_stdio_parse_error(error: &str) {
    eprintln!(
        "{}",
        json!({
            "event": "mcp.stdio_parse_error",
            "message": error,
        })
    );
}

pub(in crate::adapters) fn write_mcp_message<W: Write>(
    output: &mut W,
    message: &serde_json::Value,
) -> Result<(), String> {
    let body = serde_json::to_string(message).map_err(|error| error.to_string())?;
    writeln!(output, "{body}").map_err(|error| error.to_string())?;
    output.flush().map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
