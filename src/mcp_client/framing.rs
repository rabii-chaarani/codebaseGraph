use super::*;
pub(super) fn body_length(head: &str) -> Option<usize> {
    let mut content_length = None;
    let mut chunked = false;
    for line in head.lines().skip(1) {
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse::<usize>().ok();
            } else if name.trim().eq_ignore_ascii_case("transfer-encoding") {
                chunked = value
                    .split(',')
                    .any(|encoding| encoding.trim().eq_ignore_ascii_case("chunked"));
            }
        }
    }
    content_length.filter(|_| !chunked)
}
pub(super) fn end(start: usize, length: usize) -> Result<usize, String> {
    start
        .checked_add(length)
        .filter(|length| *length <= MAX_RESPONSE_BYTES)
        .ok_or_else(|| "managed MCP daemon response exceeded the bounded size".to_string())
}
