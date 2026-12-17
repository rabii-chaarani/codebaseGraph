use serde_json::json;
use std::time::Duration;
mod request;
mod response;
pub(super) fn http_json_request(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Ok(http_json_response(port, method, path, headers, body)?.payload)
}

pub(super) struct HttpClientResponse {
    pub(super) payload: serde_json::Value,
    pub(super) headers: std::collections::BTreeMap<String, String>,
}

pub(super) fn http_json_response(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&serde_json::Value>,
) -> Result<HttpClientResponse, String> {
    let mut stream = request::send(port, method, path, headers, body, Duration::from_secs(2))?;
    response::read(&mut stream)
}
use std::net::TcpStream;
fn connect(port: u16, timeout: Duration) -> Result<TcpStream, String> {
    let stream = TcpStream::connect(("127.0.0.1", port))
        .map_err(|error| format!("failed to connect to managed MCP daemon: {error}"))?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|error| error.to_string())?;
    Ok(stream)
}
