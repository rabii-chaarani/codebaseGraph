pub(super) fn prefix_and_tail(bytes: &[u8]) -> (&[u8], &[u8]) {
    let prefix_len = if bytes.len() >= 2048 && &bytes[1024..1032] == b"CGWOUT01" {
        2048
    } else {
        1024
    };
    bytes.split_at(prefix_len)
}
