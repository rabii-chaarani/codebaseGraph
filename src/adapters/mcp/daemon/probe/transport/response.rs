use super::*;
use std::{io::Read, net::TcpStream};
pub(super) fn read(stream: &mut TcpStream) -> Result<HttpClientResponse, String> {
    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .map_err(|error| format!("failed to read managed MCP daemon response: {error}"))?;
    decode(&response)
}
fn decode(response: &[u8]) -> Result<HttpClientResponse, String> {
    let split = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "managed MCP daemon returned an invalid HTTP response".to_string())?;
    let head = String::from_utf8_lossy(&response[..split]);
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(500);
    let payload = serde_json::from_slice::<serde_json::Value>(&response[split + 4..])
        .unwrap_or_else(|_| json!({}));
    if status / 100 != 2 {
        return Err(format!(
            "managed MCP daemon returned HTTP {status}: {payload}"
        ));
    }
    let headers = head
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();
    Ok(HttpClientResponse { payload, headers })
}
