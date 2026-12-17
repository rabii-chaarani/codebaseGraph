use super::*;
impl Connection {
    pub(super) fn new(id: u64, stream: TcpStream) -> Self {
        Self {
            id,
            stream,
            accepted_at: Instant::now(),
            request_bytes: Vec::new(),
            header_end: None,
            content_length: None,
            request: None,
            waiting_job: None,
            response_bytes: None,
            response_offset: 0,
            response_ready_at: None,
            close: false,
        }
    }

    pub(super) fn set_response(&mut self, response: HttpResponse, now: Instant) {
        match encode_http_response(response) {
            Ok(bytes) => {
                self.response_bytes = Some(bytes);
                self.response_offset = 0;
                self.response_ready_at = Some(now);
            }
            Err(_) => self.close = true,
        }
    }
}

fn encode_http_response(response: HttpResponse) -> Result<Vec<u8>, String> {
    let body = if response.status == 202 || response.status == 405 {
        Vec::new()
    } else {
        serde_json::to_vec(&response.payload).map_err(|error| error.to_string())?
    };
    let mut bytes = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        response.status,
        super::super::http::http_reason(response.status),
        body.len()
    )
    .into_bytes();
    for (name, value) in response.headers {
        bytes.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
    }
    bytes.extend_from_slice(b"\r\n");
    bytes.extend_from_slice(&body);
    Ok(bytes)
}
