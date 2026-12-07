pub(super) fn integer(bytes: &[u8]) -> Option<usize> {
    let offset = usize::from(bytes.first() == Some(&b'-'));
    match bytes.get(offset) {
        Some(b'0') => Some(offset + 1),
        Some(b'1'..=b'9') => Some(end(bytes, offset + 1)),
        _ => None,
    }
}

pub(super) fn end(bytes: &[u8], mut offset: usize) -> usize {
    while bytes.get(offset).is_some_and(u8::is_ascii_digit) {
        offset += 1;
    }
    offset
}
