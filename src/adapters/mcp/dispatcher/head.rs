#[derive(Debug)]
pub(super) struct ParsedHead {
    pub(super) method: String,
    pub(super) path: String,
    pub(super) headers: std::collections::BTreeMap<String, String>,
    pub(super) content_length: usize,
}
pub(super) fn parse_http_head(bytes: &[u8]) -> Result<ParsedHead, String> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text.split("\r\n");
    let request_line = lines
        .next()
        .ok_or_else(|| "HTTP request is missing a request line".to_string())?;
    let (method, path) = request_target(request_line);
    let mut headers = std::collections::BTreeMap::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }
    let content_length = match headers.get("content-length") {
        Some(raw) => raw
            .parse::<usize>()
            .map_err(|_| "Content-Length must be an integer".to_string())?,
        None => 0,
    };
    Ok(ParsedHead {
        method,
        path,
        headers,
        content_length,
    })
}

pub(super) fn request_target(request_line: &str) -> (String, String) {
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let raw_path = parts.next().unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or(raw_path).to_string();
    (method, path)
}
