use super::*;
pub(super) fn read_request_tick(connection: &mut Connection, now: Instant) -> ReadProgress {
    if connection.header_end.is_none()
        && now.saturating_duration_since(connection.accepted_at) >= HEADER_TIMEOUT
    {
        return ReadProgress::Respond(request_error(408, "HTTP request headers timed out"));
    }
    if now.saturating_duration_since(connection.accepted_at) >= REQUEST_TIMEOUT {
        return ReadProgress::Respond(request_error(408, "HTTP request timed out"));
    }

    if !receive::read_chunk(connection) {
        return ReadProgress::Closed;
    }
    headers::inspect(connection).unwrap_or_else(|| body(connection))
}
fn body(connection: &Connection) -> ReadProgress {
    let (Some(header_end), Some(content_length)) =
        (connection.header_end, connection.content_length)
    else {
        return ReadProgress::Pending;
    };
    if connection.request_bytes.len() < header_end + content_length {
        return ReadProgress::Pending;
    }
    let parsed = match parse_http_head(&connection.request_bytes[..header_end - 4]) {
        Ok(parsed) => parsed,
        Err(message) => return ReadProgress::Respond(request_error(400, &message)),
    };
    let body = connection.request_bytes[header_end..header_end + content_length].to_vec();
    ReadProgress::Ready(HttpRequest {
        method: parsed.method,
        path: parsed.path,
        headers: parsed.headers,
        body,
        body_too_large: false,
    })
}
