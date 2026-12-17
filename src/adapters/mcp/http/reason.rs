pub(in crate::adapters) fn http_reason(status: u16) -> &'static str {
    const PHRASES: &[(u16, &str)] = &[
        (200, "OK"),
        (202, "Accepted"),
        (400, "Bad Request"),
        (401, "Unauthorized"),
        (403, "Forbidden"),
        (404, "Not Found"),
        (405, "Method Not Allowed"),
        (408, "Request Timeout"),
        (413, "Payload Too Large"),
        (431, "Request Header Fields Too Large"),
    ];
    PHRASES
        .iter()
        .find(|(code, _)| *code == status)
        .map_or("Internal Server Error", |(_, phrase)| *phrase)
}
