use super::*;
pub(super) fn loopback_http_json_request_with_hook_deadline(
    endpoint: &str,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&Value>,
    timeout: Duration,
    hook_deadline: Option<Instant>,
) -> Result<McpHttpResponse, String> {
    let io_deadline = budget::deadline(timeout, hook_deadline)?;
    let port = endpoint_port(endpoint)?;
    let body = body
        .map(serde_json::to_vec)
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or_default();

    let remaining = remaining_until(io_deadline, "managed MCP request")?;
    let address = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let mut stream = TcpStream::connect_timeout(&address, remaining)
        .map_err(|error| format_io_error("failed to connect to managed MCP daemon", error))?;

    let mut request = head(method, path, port, body.len(), headers);
    append_timeout(&mut request, hook_deadline, io_deadline)?;
    send(&mut stream, &request, &body, io_deadline)?;
    response::parse(&read_http_response(&mut stream, io_deadline)?)
}
