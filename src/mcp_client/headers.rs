use super::*;

pub(super) fn head(
    method: &str,
    path: &str,
    port: u16,
    body_len: usize,
    headers: &[(&str, &str)],
) -> String {
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        body_len
    );
    for (name, value) in headers {
        request.push_str(name);
        request.push_str(": ");
        request.push_str(value);
        request.push_str("\r\n");
    }
    request
}
pub(super) fn append_timeout(
    request: &mut String,
    hook_deadline: Option<Instant>,
    io_deadline: Instant,
) -> Result<(), String> {
    // Compute hook metadata only after connect and directly before writing the
    // request. This keeps the header aligned with the budget that remains when
    // the server receives the call, instead of the budget at hook dispatch.
    if let Some(timeout_ms) = hook_deadline
        .map(|deadline| hook_timeout_header_value(deadline, io_deadline))
        .transpose()?
    {
        request.push_str(HOOK_TIMEOUT_HEADER);
        request.push_str(": ");
        request.push_str(&timeout_ms);
        request.push_str("\r\n");
    }
    request.push_str("\r\n");
    Ok(())
}
pub(super) fn send(
    stream: &mut TcpStream,
    request: &str,
    body: &[u8],
    io_deadline: Instant,
) -> Result<(), String> {
    write_all_until(
        stream,
        request.as_bytes(),
        io_deadline,
        "failed to write managed MCP request",
    )?;
    write_all_until(
        stream,
        body,
        io_deadline,
        "failed to write managed MCP request body",
    )?;
    Ok(())
}
