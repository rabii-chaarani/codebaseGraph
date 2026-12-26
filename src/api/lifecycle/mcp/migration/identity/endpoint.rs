use super::*;
pub(super) fn url(http: &Value) -> Result<(&str, u16), String> {
    let url = http["url"].as_str().ok_or("Missing legacy MCP URL")?;
    let port = url
        .strip_prefix("http://127.0.0.1:")
        .and_then(|s| s.strip_suffix("/mcp"))
        .and_then(|s| s.parse::<std::num::NonZeroU16>().ok())
        .ok_or("Invalid legacy loopback endpoint")?;
    if url != format!("http://127.0.0.1:{port}/mcp") {
        return Err("Noncanonical legacy URL".into());
    }
    Ok((url, port.get()))
}
