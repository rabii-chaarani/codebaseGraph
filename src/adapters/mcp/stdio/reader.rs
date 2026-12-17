use super::*;
pub(in crate::adapters) fn read_mcp_message<R: BufRead, W: Write>(
    input: &mut R,
    output: &mut W,
) -> Result<Option<serde_json::Value>, String> {
    let mut line = String::new();
    let bytes = input
        .read_line(&mut line)
        .map_err(|error| format!("failed to read MCP frame: {error}"))?;
    if bytes == 0 {
        return Ok(None);
    }
    if !line.to_ascii_lowercase().starts_with("content-length:") {
        return payload::decode(line.as_bytes(), output);
    }
    let Some(length) = line
        .split_once(':')
        .and_then(|(_, s)| s.trim().parse().ok())
    else {
        payload::invalid_length(output)?;
        return Ok(None);
    };
    payload::decode(&frame::read_body(input, length)?, output)
}
