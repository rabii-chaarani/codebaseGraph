use super::*;
pub(super) fn inspect(connection: &mut Connection) -> Option<ReadProgress> {
    if connection.header_end.is_some() {
        return None;
    }
    let Some(end) = find_header_end(&connection.request_bytes) else {
        return (connection.request_bytes.len() > MAX_HTTP_HEADER_BYTES).then(too_large);
    };
    if end + 4 > MAX_HTTP_HEADER_BYTES {
        return Some(too_large());
    }
    let parsed = match parse_http_head(&connection.request_bytes[..end]) {
        Ok(parsed) => parsed,
        Err(message) => return Some(ReadProgress::Respond(request_error(400, &message))),
    };
    connection.header_end = Some(end + 4);
    connection.content_length = Some(parsed.content_length);
    (parsed.content_length > MAX_HTTP_BODY_BYTES).then(|| {
        ReadProgress::Ready(HttpRequest {
            method: parsed.method,
            path: parsed.path,
            headers: parsed.headers,
            body: Vec::new(),
            body_too_large: true,
        })
    })
}
fn too_large() -> ReadProgress {
    ReadProgress::Respond(request_error(431, "HTTP request headers are too large"))
}
pub(super) fn find_header_end(buffer: &[u8]) -> Option<usize> {
    buffer.windows(4).position(|window| window == b"\r\n\r\n")
}
